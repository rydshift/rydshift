//! The codec of a struct or an enum, written out in place over the codecs of its fields. One that
//! holds itself, behind a box or in a collection, is the runtime's `recursive` codec, handed the
//! codec it makes for the values of its own type inside it.

use oxc_ast::ast::{BinaryOperator, Expression as JsExpression, Statement};
use rydshift_ir::adt::{Adt, AdtKind, Fields, Opaque, Pointer, Representation, Variant};
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use super::super::super::TsCodegen;
use super::super::super::runtime::island::IslandMember;
use super::{Crossing, WireRecord, untyped};
use crate::names::Positional;
use crate::runtime::javascript::AdtField;

/// Where the codec being written takes values: to the island, or in a worker's message, whose
/// codecs of one type differ.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Bound {
    Island,
    Message,
}

impl Bound {
    fn of(crossing: Crossing<'_>) -> Self {
        match crossing {
            Crossing::Island => Bound::Island,
            Crossing::Message(_) => Bound::Message,
        }
    }
}

/// A record whose codec is being written, the name a codec of its own type inside it refers back
/// to it by, whether one did, and whether its codec refers to one written around it, which keeps
/// it where it is written.
pub(crate) struct WritingRecord {
    ty: Type,
    bound: Bound,
    name: String,
    referred: bool,
    open: bool,
}

impl<'a> TsCodegen<'_, 'a> {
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
                let held = record
                    .adt
                    .field_type(&field.ty, record.arguments, record.constants);
                // A field that refers to a type parameter's value is of either form its values
                // have, and of one the crate addresses the `Ref`.
                let part = if self.generic_places(&field.ty, &held) {
                    self.js.as_type(part, self.compile_type(&held))
                } else {
                    part
                };
                self.write_part(&held, record.crossing, writer, part, span)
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
    pub(super) fn record_wire(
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
        let fields = match (&adt.representation, crossing) {
            (Representation::Fields(fields), _) => fields,
            // A value of a `Copy` type is the program's until it no longer reaches it.
            (
                Representation::Opaque(Opaque {
                    drop: Some(release),
                    copy: Some(_),
                    ..
                }),
                Crossing::Island,
            ) => {
                return self.js.call(
                    self.island_member(IslandMember::CopiedHandle),
                    [self.island_instance(), self.js.string(release)],
                );
            }
            (Representation::Opaque(opaque), Crossing::Island) => {
                return self.island_member(match opaque.pointer {
                    Pointer::Thin => IslandMember::Handle,
                    Pointer::Wide => IslandMember::WideHandle,
                });
            }
            // A worker has an island of its own, where no handle of this one holds anything.
            (Representation::Opaque(_), Crossing::Message(_)) => {
                return self.uncrossed(span, crossing, "a value that stays in an island");
            }
        };
        // Codecs that find the parts of what they write are the call's own.
        if matches!(crossing, Crossing::Island)
            && !self.places_answer()
            && let Some(name) = self.island_codecs.borrow().get(ty)
        {
            return self.js.ident(name);
        }
        // A record that holds itself refers back to the codec being written for it, and every
        // record written inside it is kept where it is written.
        let bound = Bound::of(crossing);
        let own = {
            let mut writing = self.writing_records.borrow_mut();
            let found = writing
                .iter()
                .position(|record| record.ty == *ty && record.bound == bound);
            found.map(|position| {
                for inner in writing.iter_mut().skip(position.saturating_add(1)) {
                    inner.open = true;
                }
                writing.get_mut(position).map(|record| {
                    record.referred = true;
                    record.name.clone()
                })
            })
        };
        if let Some(Some(name)) = own {
            return self.js.ident(&name);
        }
        let name = self.names.borrow_mut().fresh("own");
        self.writing_records.borrow_mut().push(WritingRecord {
            ty: ty.clone(),
            bound,
            name: name.clone(),
            referred: false,
            open: false,
        });
        let outer_scoped = self.codec_scoped.replace(false);
        let fields_codec = self.fields_wire(ty, record, fields, span);
        let scoped = self
            .codec_scoped
            .replace(outer_scoped || self.codec_scoped.get());
        let written = self.writing_records.borrow_mut().pop();
        let codec = if written.as_ref().is_some_and(|writing| writing.referred) {
            self.js.call_typed(
                self.island_member(IslandMember::Recursive),
                vec![self.compile_type(ty)],
                [self.js.arrow_expr(vec![untyped(&name)], fields_codec)],
            )
        } else {
            fields_codec
        };
        let open = written.is_none_or(|writing| writing.open);
        // A type that names a parameter, even one no field holds, is named only where the
        // parameter is in scope.
        let mut parameters = Vec::new();
        ty.collect_parameters(&mut parameters);
        if !matches!(crossing, Crossing::Island)
            || open
            || scoped
            || self.places_answer()
            || !parameters.is_empty()
        {
            return codec;
        }
        self.island_codec(ty, codec)
    }

    /// `codec`, the codec of `ty` an island reads, declared once by its module and made the
    /// first time it is used: each place a value of the type crosses names it.
    fn island_codec(&self, ty: &Type, codec: JsExpression<'a>) -> JsExpression<'a> {
        let name = Positional::IslandCodec.name(self.island_codecs.borrow().len());
        let lazy = self.js.call_typed(
            self.island_member(IslandMember::Lazy),
            vec![self.compile_type(ty)],
            [self.js.arrow_expr(Vec::new(), codec)],
        );
        self.island_codec_statements
            .borrow_mut()
            .push(self.js.let_decl(&name, None, Some(lazy), true));
        self.island_codecs
            .borrow_mut()
            .insert(ty.clone(), name.clone());
        self.js.ident(&name)
    }

    /// How the parts of a value of a variant of `record` are found: each field by its key and
    /// codec.
    fn variant_parts(
        &self,
        record: WireRecord<'_>,
        index: usize,
        variant: &Variant,
        span: SpanId,
    ) -> Vec<(String, JsExpression<'a>)> {
        variant
            .fields
            .iter()
            .enumerate()
            .map(|(field_index, field)| {
                (
                    self.field_key(record.adt.symbol, index, field_index, span),
                    self.crossing_wire(
                        &record
                            .adt
                            .field_type(&field.ty, record.arguments, record.constants),
                        record.crossing,
                        span,
                    ),
                )
            })
            .collect()
    }

    /// The codec of a record's values, field by field.
    fn fields_wire(
        &self,
        ty: &Type,
        record: WireRecord<'_>,
        fields: &Fields,
        span: SpanId,
    ) -> JsExpression<'a> {
        let crossing = record.crossing;
        let variant_number = |index: usize| {
            self.js
                .number(f64::from(u32::try_from(index).unwrap_or(u32::MAX)))
        };
        match (fields.kind, fields.variants.as_slice()) {
            (AdtKind::Struct, [fields]) => self.written_wire(
                ty,
                |writer, value| self.write_fields(record, 0, fields, writer, value, span),
                |reader| self.read_fields(record, 0, fields, reader, span),
                self.record_part(|| vec![(None, self.variant_parts(record, 0, fields, span))]),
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
                self.record_part(|| {
                    variants
                        .iter()
                        .enumerate()
                        .map(|(index, variant)| {
                            (
                                Some(variant.name.clone()),
                                self.variant_parts(record, index, variant, span),
                            )
                        })
                        .collect()
                }),
            ),
        }
    }
}
