//! The codec of a value that crosses as bytes, to an island or in a worker's message, as an
//! expression: a member of the runtime's `Island` namespace for a value it knows, and for a
//! tuple, a struct or an enum the codec written out in place over the codecs of its parts.

use oxc_ast::ast::{BinaryOperator, Expression as JsExpression, Statement};
use rydshift_ir::adt::{Adt, AdtKind, Opaque, Representation, Variant};
use rydshift_ir::call::{ConstArgument, Proof};
use rydshift_ir::island::home::Scalar;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use super::super::TsCodegen;
use super::super::js::Param as JsParam;
use super::super::runtime::RuntimeValue;
use super::super::runtime::island::{CodecMethod, IslandMember, codec};
use crate::runtime::javascript::AdtField;

/// Where a value crosses: to the program's island, whose Rust half of each codec is fixed, or in
/// a worker's message, read back by the program itself with the records `Message` holds for
/// what its collections keep.
#[derive(Clone, Copy)]
pub(crate) enum Crossing<'p> {
    Island,
    Message(&'p [Proof]),
}

/// A parameter whose type is whatever it is handed to says.
pub(super) fn untyped<'a>(name: &str) -> JsParam<'a> {
    JsParam {
        name: name.to_owned(),
        ty: None,
        optional: false,
    }
}

#[derive(Clone, Copy)]
struct WireRecord<'ir> {
    adt: &'ir Adt,
    arguments: &'ir [Type],
    constants: &'ir [ConstArgument],
    crossing: Crossing<'ir>,
}

impl<'a> TsCodegen<'_, 'a> {
    pub(crate) fn island_member(&self, member: IslandMember) -> JsExpression<'a> {
        self.runtime_member(RuntimeValue::Island, member.as_str())
    }

    /// `<codec>.<method>(arguments)`.
    pub(super) fn codec_call(
        &self,
        codec: JsExpression<'a>,
        method: CodecMethod,
        arguments: impl IntoIterator<Item = JsExpression<'a>>,
    ) -> JsExpression<'a> {
        self.js
            .call(self.js.member(codec, method.as_str()), arguments)
    }

    pub(super) fn uncrossed(
        &self,
        span: SpanId,
        crossing: Crossing<'_>,
        what: &str,
    ) -> JsExpression<'a> {
        self.rejected(
            span,
            match crossing {
                Crossing::Island => {
                    format!("rydshift: {what} was selected to cross to an island, and has no codec")
                }
                Crossing::Message(_) => {
                    format!("rydshift: {what} is part of a worker's message, and has no codec")
                }
            },
        )
    }

    /// The codec of the scalar `scalar`.
    pub(super) fn scalar_wire(&self, scalar: Scalar) -> JsExpression<'a> {
        self.runtime_member(RuntimeValue::Island, codec(scalar, self.program.integers))
    }

    /// The codec of a value of type `ty` that crosses to the island.
    pub(crate) fn wire(&self, ty: &Type, span: SpanId) -> JsExpression<'a> {
        self.crossing_wire(ty, Crossing::Island, span)
    }

    /// The codec of a value of type `ty` in a worker's message, whose collections keep the
    /// records `proofs` names.
    pub(crate) fn message_wire(
        &self,
        ty: &Type,
        proofs: &[Proof],
        span: SpanId,
    ) -> JsExpression<'a> {
        self.crossing_wire(ty, Crossing::Message(proofs), span)
    }

    /// The codec of a value of type `ty` that crosses where `crossing` says.
    pub(super) fn crossing_wire(
        &self,
        ty: &Type,
        crossing: Crossing<'_>,
        span: SpanId,
    ) -> JsExpression<'a> {
        if let Some(scalar) = Scalar::of(ty) {
            return self.scalar_wire(scalar);
        }
        match ty {
            Type::Unit => self.island_member(IslandMember::Unit),
            Type::Str => self.island_member(IslandMember::Text),
            // What is borrowed crosses as what it borrows.
            Type::Reference {
                mutable: false,
                pointee,
            } => self.crossing_wire(pointee, crossing, span),
            Type::Slice(element) => self.js.call(
                self.island_member(IslandMember::Vec),
                [self.crossing_wire(element, crossing, span)],
            ),
            // An array of a length generic code is handed or computes crosses at that length.
            Type::Array { element, length } => match self.array_length(length, span) {
                Some(length) => self.js.call(
                    self.island_member(IslandMember::Array),
                    [self.crossing_wire(element, crossing, span), length],
                ),
                None => self.js.undefined(),
            },
            Type::Std(standard, arguments) => {
                self.standard_wire(*standard, ty, arguments, crossing, span)
            }
            Type::Tuple(fields) => self.tuple_wire(ty, fields, crossing, span),
            Type::Adt(symbol, _, _) => match self.index.adt(*symbol) {
                Some(adt) => self.record_wire(ty, adt, crossing, span),
                None => self.uncrossed(span, crossing, "a type no crate of the program declares"),
            },
            // A type the item is handed the codec of, for the messages of a worker it spawns.
            Type::Parameter(_) | Type::Projection { .. }
                if matches!(crossing, Crossing::Message(_))
                    && self.handed_codec(ty, span).is_some() =>
            {
                match self.handed_codec(ty, span) {
                    Some(codec) => self.js.member(codec, "wire"),
                    None => self.uncrossed(span, crossing, "a type parameter with no codec"),
                }
            }
            // A value of no value, which no message holds.
            Type::Never if matches!(crossing, Crossing::Message(_)) => {
                self.island_member(IslandMember::Never)
            }
            // A trait object crosses as the key of the place it was made at, then its value.
            Type::TraitObject(_) if matches!(crossing, Crossing::Message(_)) => self.js.call_typed(
                self.island_member(IslandMember::DynObject),
                vec![self.compile_type(ty)],
                [],
            ),
            // A function crosses as the key the program registered it under.
            Type::Function { .. } if matches!(crossing, Crossing::Message(_)) => {
                self.js.call_typed(
                    self.island_member(IslandMember::FunctionValue),
                    vec![self.compile_type(ty)],
                    [],
                )
            }
            Type::Never
            | Type::Bool
            | Type::Char
            | Type::Int(_)
            | Type::Float(_)
            | Type::Parameter(_)
            | Type::Projection { .. }
            | Type::Reference { mutable: true, .. }
            | Type::Function { .. }
            | Type::TraitObject(_)
            | Type::Host(_) => self.uncrossed(
                span,
                crossing,
                "a value of a type with no bytes to cross as",
            ),
        }
    }

    /// `Island.of<T>({ encode: (writer, value) => { ... }, decode: (reader) => ... })`: a
    /// codec written out in place, whose parts `encode` writes given the writer and the
    /// value, and whose value `decode` gives given the reader.
    fn written_wire(
        &self,
        ty: &Type,
        encode: impl FnOnce(&str, &str) -> Vec<Statement<'a>>,
        decode: impl FnOnce(&str) -> JsExpression<'a>,
    ) -> JsExpression<'a> {
        let writer = self.names.borrow_mut().fresh("writer");
        let value = self.names.borrow_mut().fresh("value");
        let reader = self.names.borrow_mut().fresh("reader");
        let codec = self.js.object([
            (
                CodecMethod::Encode.as_str().to_owned(),
                self.js.arrow(
                    vec![untyped(&writer), untyped(&value)],
                    None,
                    encode(&writer, &value),
                ),
            ),
            (
                CodecMethod::Decode.as_str().to_owned(),
                self.js.arrow_expr(vec![untyped(&reader)], decode(&reader)),
            ),
        ]);
        self.js.call_typed(
            self.island_member(IslandMember::Of),
            vec![self.compile_type(ty)],
            [codec],
        )
    }

    /// The statement that writes `part` with the codec of its type.
    fn write_part(
        &self,
        ty: &Type,
        crossing: Crossing<'_>,
        writer: &str,
        part: JsExpression<'a>,
        span: SpanId,
    ) -> Statement<'a> {
        self.js.expr_stmt(self.codec_call(
            self.crossing_wire(ty, crossing, span),
            CodecMethod::Encode,
            [self.js.ident(writer), part],
        ))
    }

    fn read_part(
        &self,
        ty: &Type,
        crossing: Crossing<'_>,
        reader: &str,
        span: SpanId,
    ) -> JsExpression<'a> {
        self.codec_call(
            self.crossing_wire(ty, crossing, span),
            CodecMethod::Decode,
            [self.js.ident(reader)],
        )
    }

    /// A tuple is an array of its fields, each written in order.
    fn tuple_wire(
        &self,
        ty: &Type,
        fields: &[Type],
        crossing: Crossing<'_>,
        span: SpanId,
    ) -> JsExpression<'a> {
        self.written_wire(
            ty,
            |writer, value| {
                fields
                    .iter()
                    .enumerate()
                    .map(|(index, field)| {
                        let part = self.js.member(self.js.ident(value), &index.to_string());
                        self.write_part(field, crossing, writer, part, span)
                    })
                    .collect()
            },
            |reader| {
                self.js.array(
                    fields
                        .iter()
                        .map(|field| self.read_part(field, crossing, reader, span)),
                )
            },
        )
    }

    /// The statements that write the fields of a variant of `adt`, read off `value`.
    fn write_fields(
        &self,
        record: WireRecord<'_>,
        index: usize,
        variant: &Variant,
        writer: &str,
        value: &str,
        span: SpanId,
    ) -> Vec<Statement<'a>> {
        variant
            .fields
            .iter()
            .enumerate()
            .map(|(field_index, field)| {
                let key = self.field_key(record.adt.symbol, index, field_index, span);
                let part = self.js.member(self.js.ident(value), &key);
                self.write_part(
                    &record
                        .adt
                        .field_type(&field.ty, record.arguments, record.constants),
                    record.crossing,
                    writer,
                    part,
                    span,
                )
            })
            .collect()
    }

    /// The object that is a value of a variant of `adt`, each field read in order. An enum's
    /// carries the name of the variant.
    fn read_fields(
        &self,
        record: WireRecord<'_>,
        index: usize,
        variant: &Variant,
        reader: &str,
        span: SpanId,
    ) -> JsExpression<'a> {
        let is_enum = record
            .adt
            .fields()
            .is_some_and(|fields| fields.kind == AdtKind::Enum);
        let tag = is_enum.then(|| {
            (
                AdtField::Tag.as_str().to_owned(),
                self.js.string(&variant.name),
            )
        });
        let fields = variant
            .fields
            .iter()
            .enumerate()
            .map(|(field_index, field)| {
                (
                    self.field_key(record.adt.symbol, index, field_index, span),
                    self.read_part(
                        &record
                            .adt
                            .field_type(&field.ty, record.arguments, record.constants),
                        record.crossing,
                        reader,
                        span,
                    ),
                )
            });
        self.js.object(tag.into_iter().chain(fields))
    }

    /// A struct is its fields in the order they are declared. An enum is the number of its
    /// variant and then the variant's fields; one whose variants have no fields is the name
    /// of its variant in the program, and only the number crosses. A value that stays in the
    /// island is the handle it is held by.
    fn record_wire(
        &self,
        ty: &Type,
        adt: &Adt,
        crossing: Crossing<'_>,
        span: SpanId,
    ) -> JsExpression<'a> {
        let Type::Adt(_, arguments, constants) = ty else {
            return self.uncrossed(span, crossing, "a record codec requested for another type");
        };
        let record = WireRecord {
            adt,
            arguments,
            constants,
            crossing,
        };
        let variant_number = |index: usize| {
            self.js
                .number(f64::from(u32::try_from(index).unwrap_or(u32::MAX)))
        };
        let fields = match (&adt.representation, crossing) {
            (Representation::Fields(fields), _) => fields,
            // A value of a `Copy` type is the program's until it no longer reaches it.
            (
                Representation::Opaque(Opaque {
                    drop: Some(release),
                    copy: Some(_),
                }),
                Crossing::Island,
            ) => {
                return self.js.call(
                    self.island_member(IslandMember::CopiedHandle),
                    [self.island_instance(), self.js.string(release)],
                );
            }
            (Representation::Opaque(_), Crossing::Island) => {
                return self.island_member(IslandMember::Handle);
            }
            // A worker has an island of its own, where no handle of this one holds anything.
            (Representation::Opaque(_), Crossing::Message(_)) => {
                return self.uncrossed(span, crossing, "a value that stays in an island");
            }
        };
        match (fields.kind, fields.variants.as_slice()) {
            (AdtKind::Struct, [fields]) => self.written_wire(
                ty,
                |writer, value| self.write_fields(record, 0, fields, writer, value, span),
                |reader| self.read_fields(record, 0, fields, reader, span),
            ),
            (AdtKind::Struct, _) => {
                self.uncrossed(span, crossing, "a struct of other than one shape")
            }
            (AdtKind::Enum, variants) if fields.is_fieldless_enum() => {
                let names = self
                    .js
                    .array(variants.iter().map(|variant| self.js.string(&variant.name)));
                self.js.call_typed(
                    self.island_member(IslandMember::Names),
                    vec![self.compile_type(ty)],
                    [names],
                )
            }
            (AdtKind::Enum, variants) => self.written_wire(
                ty,
                |writer, value| {
                    // The last variant is whatever none of the others is.
                    let mut written: Option<Vec<Statement<'a>>> = None;
                    for (index, variant) in variants.iter().enumerate().rev() {
                        let mut body = vec![self.js.expr_stmt(self.js.call(
                            self.island_member(IslandMember::WriteVariant),
                            [self.js.ident(writer), variant_number(index)],
                        ))];
                        body.extend(self.write_fields(record, index, variant, writer, value, span));
                        written =
                            Some(match written {
                                None => body,
                                Some(rest) => {
                                    vec![self.js.if_stmt(
                                        self.js.binary(
                                            self.js.member(
                                                self.js.ident(value),
                                                AdtField::Tag.as_str(),
                                            ),
                                            BinaryOperator::StrictEquality,
                                            self.js.string(&variant.name),
                                        ),
                                        body,
                                        Some(rest),
                                    )]
                                }
                            });
                    }
                    written.unwrap_or_default()
                },
                |reader| {
                    let readers = variants.iter().enumerate().map(|(index, variant)| {
                        let inner = self.names.borrow_mut().fresh("reader");
                        self.js.arrow_expr(
                            vec![untyped(&inner)],
                            self.read_fields(record, index, variant, &inner, span),
                        )
                    });
                    self.js.call_typed(
                        self.island_member(IslandMember::Variant),
                        vec![self.compile_type(ty)],
                        [self.js.ident(reader), self.js.array(readers)],
                    )
                },
            ),
        }
    }
}
