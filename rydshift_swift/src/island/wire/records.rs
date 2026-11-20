//! The codec of a struct or an enum of the crate's, written out in place as a static function of
//! the type, `_islandCodec()`: its local `encode` writes a value's fields over their codecs and
//! its local `decode` reads them back.

use rydshift_ir::adt::{Adt, AdtKind, Fields, Representation, Variant};
use rydshift_ir::island::home::IslandHome;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use super::{CODEC, HANDLE, codecs, decoded, encoded};
use crate::SwiftCodegen;
use crate::generics::type_params;
use crate::items::field_name;
use crate::runtime::Runtime;
use crate::runtime::island::{Codec, IslandMember};
use crate::runtime::thrown::panics;
use crate::swift::{
    Argument, Declaration, Expression, Function as SwiftFunction, Literal, Param, Statement,
    Type as SwiftType,
};

/// The local functions a codec written out in place is made of, and what they are handed.
const ENCODE: &str = "encode";
const DECODE: &str = "decode";
const VALUE: &str = "value";
const WRITER: &str = "writer";
const READER: &str = "reader";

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
            &Type::Adt(adt.symbol, Vec::new(), Box::default()),
            Some(span),
        )?;
        let (encode, decode) = match &adt.representation {
            Representation::Opaque(_) => {
                let handle = codecs(Codec::Handle);
                (
                    vec![encoded(
                        handle.clone(),
                        Expression::name(VALUE).member(HANDLE),
                        WRITER,
                    )],
                    vec![Statement::Return(Some(
                        Expression::TypeName(ty.clone()).call_with(vec![Argument {
                            label: Some(HANDLE.to_owned()),
                            value: decoded(handle, READER),
                        }]),
                    ))],
                )
            }
            Representation::Fields(fields) => self.fields_codec(adt, fields, &ty, span)?,
        };
        let codec_type = Runtime::IslandCodec.ty(vec![ty.clone()]);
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
        let body = vec![
            local(
                ENCODE,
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
                        ty: Runtime::IslandWriter.ty(Vec::new()),
                        inout: true,
                    },
                ],
                SwiftType::unit(),
                encode,
            ),
            local(
                DECODE,
                vec![Param {
                    escaping: true,
                    label: None,
                    name: READER.to_owned(),
                    ty: Runtime::IslandReader.ty(Vec::new()),
                    inout: true,
                }],
                ty,
                decode,
            ),
            Statement::Return(Some(Runtime::IslandCodec.value().call_with(vec![
                Argument {
                    label: Some(ENCODE.to_owned()),
                    value: Expression::name(ENCODE),
                },
                Argument {
                    label: Some(DECODE.to_owned()),
                    value: Expression::name(DECODE),
                },
            ]))),
        ];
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

    /// What writes a value of a struct or an enum, `ty`, and what reads one. A struct is its
    /// fields in the order they are declared; an enum the number of its variant, then the
    /// variant's fields.
    fn fields_codec(
        &self,
        adt: &Adt,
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
                        self.island_codec(&field.ty, span)?,
                        Expression::name(VALUE).member(&field_name(field, index)),
                        WRITER,
                    ));
                }
                let (mut decode, arguments) = self.read_fields(variant, span)?;
                decode.push(Statement::Return(Some(
                    Expression::TypeName(ty.clone()).call_with(arguments),
                )));
                Some((encode, decode))
            }
            (AdtKind::Struct, _) => self.uncrossed(span, "a struct of other than one shape"),
            (AdtKind::Enum, variants) => self.enum_codec(variants, ty, span),
        }
    }

    /// An enum's: each variant written where the value is of it, and read where its number is
    /// the one read.
    fn enum_codec(
        &self,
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
                    self.island_codec(&field.ty, span)?,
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
            let (mut then, arguments) = self.read_fields(variant, span)?;
            let case = Expression::TypeName(ty.clone()).member(&variant.name);
            then.push(Statement::Return(Some(if arguments.is_empty() {
                case
            } else {
                case.call_with(arguments)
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
            Runtime::Island
                .value()
                .member("broken")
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
        variant: &Variant,
        span: SpanId,
    ) -> Option<(Vec<Statement>, Vec<Argument>)> {
        let mut read = Vec::new();
        let mut arguments = Vec::new();
        for (position, field) in variant.fields.iter().enumerate() {
            read.push(Statement::Let {
                name: field_local(position),
                ty: None,
                value: Some(decoded(self.island_codec(&field.ty, span)?, READER)),
            });
            arguments.push(Argument {
                label: field.name.clone(),
                value: Expression::Name(field_local(position)),
            });
        }
        Some((read, arguments))
    }
}
