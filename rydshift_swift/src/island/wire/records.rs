//! The codec of a struct or an enum of the crate's, written out in place as a static function of
//! the type, `_islandCodec()`: its local `encode` writes a value's fields over their codecs and
//! its local `decode` reads them back. A linked crate's type, or one generic over types, has its
//! codec written out where it crosses, at its arguments.

use rydshift_ir::adt::{Adt, AdtKind, Fields, Opaque, Pointer, Representation, Variant};
use rydshift_ir::call::ConstArgument;
use rydshift_ir::island::home::IslandHome;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::{Type, Tys};

use super::{CODEC, HANDLE, codecs, decoded, encoded, inout};
use crate::SwiftCodegen;
use crate::generics::type_params;
use crate::items::adts::held_for_call;
use crate::items::field_name;
use crate::runtime::island::{Codec, IslandMember};
use crate::runtime::thrown::panics;
use crate::runtime::{IslandType, Runtime};
use crate::swift::{
    Argument, Declaration, Expression, Function as SwiftFunction, Literal, Param, Statement,
    Type as SwiftType,
};

/// The local functions a codec written out in place is made of, and what they are handed.
const ENCODE: &str = "encode";
const DECODE: &str = "decode";
const PARTS: &str = "parts";
const EXTENT: &str = "extent";
const VALUE: &str = "value";
const WRITER: &str = "writer";
const READER: &str = "reader";

/// The arguments a record's fields are read at: none for a type of the crate's own.
#[derive(Clone, Copy)]
struct Arguments<'r> {
    types: &'r [Type],
    constants: &'r [ConstArgument],
}

/// The local `encode` and `decode` of a codec written where it crosses, numbered by how many
/// codecs are being written around it, so one of a type that holds itself names its own.
fn numbered(depth: usize) -> (String, String, String) {
    (
        format!("{ENCODE}{depth}"),
        format!("{DECODE}{depth}"),
        format!("{PARTS}{depth}"),
    )
}

/// What gives the metadata of a pointer to a value of `adt`, `ty`, that stays in the island, where
/// only a pointer knows its size: the island makes a weak reference to one dropped of it.
fn handle_extent(adt: &Adt, ty: &SwiftType) -> Option<Expression> {
    let Representation::Opaque(opaque) = &adt.representation else {
        return None;
    };
    match opaque.pointer {
        Pointer::Thin => None,
        Pointer::Wide => Some(Expression::Closure {
            params: vec![(VALUE.to_owned(), ty.clone())],
            throws: None,
            output: SwiftType::named("Swift", &["UInt"]),
            body: vec![Statement::Return(Some(
                held_for_call(opaque, Expression::name(VALUE)).member(EXTENT),
            ))],
        }),
    }
}

/// The codec the local `encode` and `decode` make, which finds the parts of a value as the local
/// `parts` says, where there is one, and gives the metadata `extent` does.
fn codec_value(
    encode: &str,
    decode: &str,
    parts: Option<&str>,
    extent: Option<Expression>,
) -> Expression {
    let mut arguments = vec![
        Argument {
            label: Some(ENCODE.to_owned()),
            value: Expression::name(encode),
        },
        Argument {
            label: Some(DECODE.to_owned()),
            value: Expression::name(decode),
        },
    ];
    arguments.extend(parts.map(|parts| {
        Argument {
            label: Some(PARTS.to_owned()),
            value: Runtime::Island(IslandType::Parts)
                .value()
                .member("fields")
                .call(vec![Expression::name(parts)]),
        }
    }));
    arguments.extend(extent.map(|value| Argument {
        label: Some(EXTENT.to_owned()),
        value,
    }));
    Runtime::Island(IslandType::Codec)
        .value()
        .call_with(arguments)
}

/// The local `encode` of a value of `ty`, and `decode`, under the names given.
fn codec_functions(
    ty: &SwiftType,
    (encode_name, encode): (&str, Vec<Statement>),
    (decode_name, decode): (&str, Vec<Statement>),
) -> Vec<Statement> {
    let local = |name: &str, params: Vec<Param>, output: SwiftType, body: Vec<Statement>| {
        Statement::Local(SwiftFunction {
            name: name.to_owned(),
            is_static: false,
            generics: Vec::new(),
            params,
            throws: Some(panics()),
            output,
            requirements: Vec::new(),
            body: Some(body),
        })
    };
    vec![
        local(
            encode_name,
            vec![
                Param {
                    escaping: true,
                    label: None,
                    name: VALUE.to_owned(),
                    ty: ty.clone(),
                    inout: false,
                },
                Param {
                    escaping: true,
                    label: None,
                    name: WRITER.to_owned(),
                    ty: Runtime::Island(IslandType::Writer).ty(Vec::new()),
                    inout: true,
                },
            ],
            SwiftType::unit(),
            encode,
        ),
        local(
            decode_name,
            vec![Param {
                escaping: true,
                label: None,
                name: READER.to_owned(),
                ty: Runtime::Island(IslandType::Reader).ty(Vec::new()),
                inout: true,
            }],
            ty.clone(),
            decode,
        ),
    ]
}

/// The type of a field declared `declared` of a value of `adt` at `arguments`.
fn field_type(adt: &Adt, arguments: Arguments<'_>, declared: &Type) -> Type {
    adt.field_type(declared, arguments.types, arguments.constants)
}

/// The name of the local each field of a value read is bound to, in order.
fn field_local(index: usize) -> String {
    format!("field{index}")
}

/// `(index as Swift.UInt32)`: the number of a variant, as the codec writes it.
fn variant_number(index: usize) -> Expression {
    Expression::Typed {
        literal: Literal::Integer {
            magnitude: u128::try_from(index).unwrap_or(u128::MAX),
            negative: false,
        },
        ty: SwiftType::named("Swift", &["UInt32"]),
    }
}

impl SwiftCodegen<'_> {
    /// The `_islandCodec()` of `adt`, where its values cross to the crate's island as bytes: a
    /// static function that gives the codec its local `encode` and `decode` make. A value that
    /// stays in the island crosses as its handle.
    pub(crate) fn island_codec_member(
        &self,
        adt: &Adt,
        span: SpanId,
    ) -> Option<Option<Declaration>> {
        if matches!(self.context.krate.island, IslandHome::None)
            || type_params(&adt.generics).next().is_some()
            || !self.crosses(adt.symbol)
        {
            return Some(None);
        }
        let ty = self.swift_type(
            &Type::Adt(adt.symbol, Tys::new(Vec::new()), Box::default()),
            Some(span),
        )?;
        let own = Arguments {
            types: &[],
            constants: &[],
        };
        let (encode, decode) = self.record_parts(adt, own, &ty, span)?;
        let codec_type = Runtime::Island(IslandType::Codec).ty(vec![ty.clone()]);
        let mut body = codec_functions(&ty, (ENCODE, encode), (DECODE, decode));
        let parts = self.record_parts_function(PARTS, adt, own, &ty, span)?;
        let named = parts.is_some().then_some(PARTS);
        body.extend(parts);
        body.push(Statement::Return(Some(codec_value(
            ENCODE,
            DECODE,
            named,
            handle_extent(adt, &ty),
        ))));
        Some(Some(Declaration::Function(SwiftFunction {
            name: CODEC.to_owned(),
            is_static: true,
            generics: Vec::new(),
            params: Vec::new(),
            throws: None,
            output: codec_type,
            requirements: Vec::new(),
            body: Some(body),
        })))
    }

    /// The codec of a value of `ty`, a struct or an enum of a linked crate's or one generic over
    /// types, written out where it crosses: a closure called at once, which declares the local
    /// `encode` and `decode` and gives the codec they make.
    pub(super) fn crossing_record_codec(&self, ty: &Type, span: SpanId) -> Option<Expression> {
        let Type::Adt(symbol, types, constants) = ty else {
            return self.uncrossed(span, "a record codec requested for another type");
        };
        let Some(adt) = self.context.index.adt(*symbol) else {
            return self.uncrossed(span, "a type no crate of the program declares");
        };
        let written = self
            .writing_records
            .borrow()
            .iter()
            .position(|writing| writing == ty);
        if let Some(depth) = written {
            let (encode, decode, parts) = numbered(depth);
            let named =
                (adt.fields().is_some() && self.answers_in_place()).then_some(parts.as_str());
            return Some(codec_value(&encode, &decode, named, None));
        }
        let depth = {
            let mut writing = self.writing_records.borrow_mut();
            let depth = writing.len();
            writing.push(ty.clone());
            depth
        };
        let arguments = Arguments { types, constants };
        let (encode_name, decode_name, parts_name) = numbered(depth);
        let written = self.swift_type(ty, Some(span)).and_then(|swift| {
            let codec = self.record_parts(adt, arguments, &swift, span)?;
            let parts = self.record_parts_function(&parts_name, adt, arguments, &swift, span)?;
            Some((swift, codec, parts))
        });
        self.writing_records.borrow_mut().pop();
        let (swift, (encode, decode), parts) = written?;
        let extent = handle_extent(adt, &swift);
        let mut body = codec_functions(&swift, (&encode_name, encode), (&decode_name, decode));
        let named = parts.is_some().then_some(parts_name.as_str());
        body.extend(parts);
        body.push(Statement::Return(Some(codec_value(
            &encode_name,
            &decode_name,
            named,
            extent,
        ))));
        Some(
            Expression::Closure {
                params: Vec::new(),
                throws: None,
                output: Runtime::Island(IslandType::Codec).ty(vec![swift]),
                body,
            }
            .call(Vec::new()),
        )
    }

    /// The local `parts` of the codec of `adt` at `arguments`, where its values have fields.
    fn record_parts_function(
        &self,
        name: &str,
        adt: &Adt,
        arguments: Arguments<'_>,
        ty: &SwiftType,
        span: SpanId,
    ) -> Option<Option<Statement>> {
        match adt.fields() {
            Some(fields) if self.answers_in_place() => self
                .parts_function(
                    name,
                    (fields, ty),
                    &|declared| field_type(adt, arguments, declared),
                    span,
                )
                .map(Some),
            Some(_) | None => Some(None),
        }
    }

    /// What writes a value of `adt` at `arguments`, `ty`, and what reads one: its handle for a
    /// value that stays in the island, and otherwise its fields.
    fn record_parts(
        &self,
        adt: &Adt,
        arguments: Arguments<'_>,
        ty: &SwiftType,
        span: SpanId,
    ) -> Option<(Vec<Statement>, Vec<Statement>)> {
        match &adt.representation {
            Representation::Opaque(opaque) => {
                let handle = codecs(match opaque.pointer {
                    Pointer::Thin => Codec::Handle,
                    Pointer::Wide => Codec::WideHandle,
                });
                let value = held_for_call(opaque, Expression::name(VALUE));
                let written = match opaque {
                    Opaque {
                        drop: Some(_),
                        copy: Some(_),
                        ..
                    } => Statement::Expression(
                        Runtime::Island(IslandType::Island)
                            .value()
                            .member(IslandMember::Kept.as_str())
                            .call(vec![value, inout(WRITER)]),
                    ),
                    Opaque { .. } => encoded(handle.clone(), value, WRITER),
                };
                Some((
                    vec![written],
                    vec![Statement::Return(Some(
                        Expression::TypeName(ty.clone()).call_with(vec![Argument {
                            label: Some(HANDLE.to_owned()),
                            value: decoded(handle, READER),
                        }]),
                    ))],
                ))
            }
            Representation::Fields(fields) => self.fields_codec(adt, arguments, fields, ty, span),
        }
    }

    /// What writes a value of a struct or an enum, `ty`, and what reads one. A struct is its
    /// fields in the order they are declared; an enum the number of its variant, then the
    /// variant's fields.
    fn fields_codec(
        &self,
        adt: &Adt,
        arguments: Arguments<'_>,
        fields: &Fields,
        ty: &SwiftType,
        span: SpanId,
    ) -> Option<(Vec<Statement>, Vec<Statement>)> {
        if self.kept_destructor_impl(adt).is_some() {
            return self.uncrossed(span, "a value that keeps its destructor");
        }
        match (fields.kind, fields.variants.as_slice()) {
            (AdtKind::Struct, [variant]) => {
                let mut encode = Vec::new();
                for (index, field) in variant.fields.iter().enumerate() {
                    encode.push(encoded(
                        self.island_codec(&field_type(adt, arguments, &field.ty), span)?,
                        Expression::name(VALUE).member(&field_name(field, index)),
                        WRITER,
                    ));
                }
                let (mut decode, made) = self.read_fields(adt, arguments, variant, span)?;
                decode.push(Statement::Return(Some(
                    Expression::TypeName(ty.clone()).call_with(made),
                )));
                Some((encode, decode))
            }
            (AdtKind::Struct, _) => self.uncrossed(span, "a struct of other than one shape"),
            (AdtKind::Enum, variants) => self.enum_codec(adt, arguments, variants, ty, span),
        }
    }

    /// An enum's: each variant written where the value is of it, and read where its number is
    /// the one read.
    fn enum_codec(
        &self,
        adt: &Adt,
        arguments: Arguments<'_>,
        variants: &[Variant],
        ty: &SwiftType,
        span: SpanId,
    ) -> Option<(Vec<Statement>, Vec<Statement>)> {
        let mut encode = Vec::new();
        let mut decode = Vec::new();
        let index = "index";
        let read_index = Expression::name(READER)
            .member(IslandMember::Variant.as_str())
            .call(Vec::new())
            .tried();
        decode.push(if variants.is_empty() {
            Statement::Assign {
                target: Expression::name("_"),
                value: read_index,
            }
        } else {
            Statement::Let {
                name: index.to_owned(),
                ty: None,
                value: Some(read_index),
            }
        });
        for (number, variant) in variants.iter().enumerate() {
            let mut then = vec![Statement::Expression(
                Expression::name(WRITER)
                    .member(IslandMember::Variant.as_str())
                    .call(vec![variant_number(number)]),
            )];
            for (position, field) in variant.fields.iter().enumerate() {
                then.push(encoded(
                    self.island_codec(&field_type(adt, arguments, &field.ty), span)?,
                    Expression::Name(field_local(position)),
                    WRITER,
                ));
            }
            then.push(Statement::Return(None));
            encode.push(Statement::IfCase {
                case: variant.name.clone(),
                bindings: (0..variant.fields.len())
                    .map(|position| Some(field_local(position)))
                    .collect(),
                value: Expression::name(VALUE),
                then,
            });
            let (mut then, made) = self.read_fields(adt, arguments, variant, span)?;
            let case = Expression::TypeName(ty.clone()).member(&variant.name);
            then.push(Statement::Return(Some(if made.is_empty() {
                case
            } else {
                case.call_with(made)
            })));
            decode.push(Statement::If {
                condition: Expression::Binary {
                    operator: "==",
                    lhs: Box::new(Expression::name(index)),
                    rhs: Box::new(variant_number(number)),
                },
                then,
                otherwise: None,
            });
        }
        // Rust has seen that the value is of one of the variants.
        encode.push(Statement::Expression(
            Runtime::Panics.value().member("unmatched").call(Vec::new()),
        ));
        // An answer of no variant breaks what the island promises: the process ends.
        decode.push(Statement::Expression(
            Runtime::Island(IslandType::Island)
                .value()
                .member(IslandMember::Broken.as_str())
                .call(vec![Expression::Literal(Literal::String(
                    "the island's answer names a variant its enum does not have".to_owned(),
                ))]),
        ));
        Some((encode, decode))
    }

    /// The statements that read each field of `variant` in order, each into a local, and those
    /// locals as the arguments of what makes the variant, each labelled as its field is declared.
    fn read_fields(
        &self,
        adt: &Adt,
        arguments: Arguments<'_>,
        variant: &Variant,
        span: SpanId,
    ) -> Option<(Vec<Statement>, Vec<Argument>)> {
        let mut read = Vec::new();
        let mut made = Vec::new();
        for (position, field) in variant.fields.iter().enumerate() {
            read.push(Statement::Let {
                name: field_local(position),
                ty: None,
                value: Some(decoded(
                    self.island_codec(&field_type(adt, arguments, &field.ty), span)?,
                    READER,
                )),
            });
            made.push(Argument {
                label: field.name.clone(),
                value: Expression::Name(field_local(position)),
            });
        }
        Some((read, made))
    }
}
