//! The codec of a value that crosses to an island as bytes, as an expression: a member of the
//! runtime's `Island` namespace for a value it knows, and for a tuple, a struct or an enum the
//! codec written out in place over the codecs of its parts.

use oxc_ast::ast::{BinaryOperator, Expression as JsExpression, Statement};
use rydshift_ir::adt::{Adt, AdtKind, Representation, Variant};
use rydshift_ir::island::home::Scalar;
use rydshift_ir::std_item::StdType;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::{ArrayLength, Type};

use super::super::TsCodegen;
use super::super::js::Param as JsParam;
use super::super::runtime::RuntimeValue;
use super::super::runtime::island::{CodecMethod, IslandMember, codec};
use super::super::runtime::ordering::TraitRecordMember;
use crate::runtime::javascript::AdtField;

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
}

impl<'a> TsCodegen<'_, 'a> {
    fn island_member(&self, member: IslandMember) -> JsExpression<'a> {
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

    fn uncrossed(&self, span: SpanId, what: &str) -> JsExpression<'a> {
        self.rejected(
            span,
            format!("rydshift: {what} was selected to cross to an island, and has no codec"),
        )
    }

    /// The codec of the scalar `scalar`.
    pub(super) fn scalar_wire(&self, scalar: Scalar) -> JsExpression<'a> {
        self.runtime_member(RuntimeValue::Island, codec(scalar, self.program.integers))
    }

    /// The codec of a value of type `ty`.
    pub(crate) fn wire(&self, ty: &Type, span: SpanId) -> JsExpression<'a> {
        if let Some(scalar) = Scalar::of(ty) {
            return self.scalar_wire(scalar);
        }
        let first =
            |arguments: &[Type]| arguments.first().map(|argument| self.wire(argument, span));
        match ty {
            Type::Unit => self.island_member(IslandMember::Unit),
            Type::Str => self.island_member(IslandMember::Text),
            Type::Std(StdType::String, _) if self.holds_string_objects() => {
                self.island_member(IslandMember::RustString)
            }
            Type::Std(StdType::String, _) => self.island_member(IslandMember::String),
            Type::Std(StdType::FmtError, _) => self.island_member(IslandMember::FmtError),
            // What is borrowed crosses as what it borrows, and so does what is boxed.
            Type::Reference {
                mutable: false,
                pointee,
            } => self.wire(pointee, span),
            Type::Std(StdType::Box, arguments) => {
                first(arguments).unwrap_or_else(|| self.uncrossed(span, "a box of nothing"))
            }
            Type::Slice(element) => self.js.call(
                self.island_member(IslandMember::Vec),
                [self.wire(element, span)],
            ),
            Type::Std(StdType::Vec, arguments) => match first(arguments) {
                Some(element) => self
                    .js
                    .call(self.island_member(IslandMember::OwnedVec), [element]),
                None => self.uncrossed(span, "a vector of nothing"),
            },
            Type::Std(StdType::HashMap, arguments) => match arguments.as_slice() {
                [key, value, Type::Std(StdType::RandomState, _)] => {
                    let Some(key_hash) = self.fixed_trait_record(TraitRecordMember::Hash, key)
                    else {
                        return self
                            .uncrossed(span, "a hash map whose key has no fixed hash record");
                    };
                    let Some(key_eq) = self.fixed_trait_record(TraitRecordMember::PartialEq, key)
                    else {
                        return self
                            .uncrossed(span, "a hash map whose key has no fixed equality record");
                    };
                    self.js.call(
                        self.island_member(IslandMember::HashMap),
                        [
                            self.wire(key, span),
                            self.wire(value, span),
                            key_hash,
                            key_eq,
                            self.table_group(),
                        ],
                    )
                }
                _ => self.uncrossed(span, "a hash map without its default randomized state"),
            },
            Type::Array {
                element,
                length: ArrayLength::Constant(length),
            } => match u32::try_from(*length) {
                Ok(length) => self.js.call(
                    self.island_member(IslandMember::Array),
                    [self.wire(element, span), self.js.number(f64::from(length))],
                ),
                Err(_) => self.uncrossed(span, "an array longer than any island's memory"),
            },
            Type::Std(StdType::Option, arguments) => match first(arguments) {
                Some(payload) => self
                    .js
                    .call(self.island_member(IslandMember::Option), [payload]),
                None => self.uncrossed(span, "an option of nothing"),
            },
            Type::Std(StdType::Result, arguments) => match arguments.as_slice() {
                [value, failure] => self.js.call(
                    self.island_member(IslandMember::Result),
                    [self.wire(value, span), self.wire(failure, span)],
                ),
                _ => self.uncrossed(span, "a result of other than two types"),
            },
            Type::Tuple(fields) => self.tuple_wire(ty, fields, span),
            Type::Adt(symbol, _, _) => match self.index.adt(*symbol) {
                Some(adt) => self.record_wire(ty, adt, span),
                None => self.uncrossed(span, "a type the crate does not declare"),
            },
            Type::Never
            | Type::Bool
            | Type::Char
            | Type::Int(_)
            | Type::Float(_)
            | Type::Parameter(_)
            | Type::Projection { .. }
            | Type::Reference { mutable: true, .. }
            | Type::Array {
                length: ArrayLength::Parameter(_),
                ..
            }
            | Type::Function { .. }
            | Type::TraitObject(_)
            | Type::Std(_, _)
            | Type::Host(_) => self.uncrossed(span, "a value of a type with no bytes to cross as"),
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
        writer: &str,
        part: JsExpression<'a>,
        span: SpanId,
    ) -> Statement<'a> {
        self.js.expr_stmt(self.codec_call(
            self.wire(ty, span),
            CodecMethod::Encode,
            [self.js.ident(writer), part],
        ))
    }

    fn read_part(&self, ty: &Type, reader: &str, span: SpanId) -> JsExpression<'a> {
        self.codec_call(
            self.wire(ty, span),
            CodecMethod::Decode,
            [self.js.ident(reader)],
        )
    }

    /// A tuple is an array of its fields, each written in order.
    fn tuple_wire(&self, ty: &Type, fields: &[Type], span: SpanId) -> JsExpression<'a> {
        self.written_wire(
            ty,
            |writer, value| {
                fields
                    .iter()
                    .enumerate()
                    .map(|(index, field)| {
                        let part = self.js.member(self.js.ident(value), &index.to_string());
                        self.write_part(field, writer, part, span)
                    })
                    .collect()
            },
            |reader| {
                self.js.array(
                    fields
                        .iter()
                        .map(|field| self.read_part(field, reader, span)),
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
                    &record.adt.field_type(&field.ty, record.arguments),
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
                        &record.adt.field_type(&field.ty, record.arguments),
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
    fn record_wire(&self, ty: &Type, adt: &Adt, span: SpanId) -> JsExpression<'a> {
        let Type::Adt(_, arguments, _) = ty else {
            return self.uncrossed(span, "a record codec requested for another type");
        };
        let record = WireRecord { adt, arguments };
        let variant_number = |index: usize| {
            self.js
                .number(f64::from(u32::try_from(index).unwrap_or(u32::MAX)))
        };
        let fields = match &adt.representation {
            Representation::Fields(fields) => fields,
            Representation::Opaque(_) => return self.island_member(IslandMember::Handle),
        };
        match (fields.kind, fields.variants.as_slice()) {
            (AdtKind::Struct, [fields]) => self.written_wire(
                ty,
                |writer, value| self.write_fields(record, 0, fields, writer, value, span),
                |reader| self.read_fields(record, 0, fields, reader, span),
            ),
            (AdtKind::Struct, _) => self.uncrossed(span, "a struct of other than one shape"),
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
