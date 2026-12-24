//! The parts of a value that can move out on its own, and their types.

use oxc_ast::ast::{BinaryOperator, Expression as JsExpression};
use rydshift_ir::body::{PartStep, StdPayload};
use rydshift_ir::constructor::TaggedVariant;
use rydshift_ir::expression::StdField;
use rydshift_ir::std_item::collection::CollectionKind;
use rydshift_ir::std_item::{EntryVariant, StdType};
use rydshift_ir::types::{Type, Tys};

use super::super::super::TsCodegen;
use super::super::super::calls::collections::collection_namespace;
use super::super::super::place::{PatternIndex, PatternPlace};
use super::super::super::runtime::collection::CollectionMethod;
use super::super::super::runtime::javascript::{
    AdtField, ReferenceField, ResultField, std_field_member,
};

/// A group of parts that exist together: the fields of one variant, or one payload.
pub(super) struct Parts<'a> {
    /// What holds when the value is this variant. None for a value that has only one.
    pub(super) when: Option<JsExpression<'a>>,
    pub(super) parts: Vec<(PartStep, PatternPlace, Type)>,
}

impl<'a> TsCodegen<'_, 'a> {
    /// The parts of an entry of a map of `map` at `place`: the occupied entry or the vacant one
    /// it is, of the entry type `entry` makes of each.
    fn entry_parts(
        &self,
        map: CollectionKind,
        entry: fn(EntryVariant) -> StdType,
        arguments: &[Type],
        place: &PatternPlace,
    ) -> Vec<Parts<'a>> {
        let occupied = || {
            self.js.call(
                self.runtime_member(
                    collection_namespace(map),
                    CollectionMethod::IsOccupied.as_str(),
                ),
                [place.read(self)],
            )
        };
        vec![
            Parts {
                when: Some(self.js.not(occupied())),
                parts: vec![(
                    PartStep::Payload(StdPayload::Vacant),
                    place.clone(),
                    Type::Std(entry(EntryVariant::Vacant), Tys::new(arguments.to_vec())),
                )],
            },
            Parts {
                when: Some(occupied()),
                parts: vec![(
                    PartStep::Payload(StdPayload::Occupied),
                    place.clone(),
                    Type::Std(entry(EntryVariant::Occupied), Tys::new(arguments.to_vec())),
                )],
            },
        ]
    }

    /// The parts of a value of type `ty` at `place` that can move on their own, in the order
    /// they are dropped, grouped by the variant they belong to.
    pub(super) fn parts_of(&self, ty: &Type, place: &PatternPlace) -> Vec<Parts<'a>> {
        let js = &self.js;
        match ty {
            Type::Tuple(fields) => vec![Parts {
                when: None,
                parts: fields
                    .iter()
                    .enumerate()
                    .map(|(field, ty)| {
                        (
                            PartStep::Field { variant: 0, field },
                            place.clone().index(PatternIndex::Number(field)),
                            ty.clone(),
                        )
                    })
                    .collect(),
            }],
            Type::Adt(symbol, arguments, constants) => {
                let Some(adt) = self.index.adt(*symbol) else {
                    return Vec::new();
                };
                let Some(fields) = self.built_fields(adt) else {
                    return Vec::new();
                };
                let single = fields.variants.len() == 1;
                fields
                    .variants
                    .iter()
                    .enumerate()
                    .map(|(variant, declared)| Parts {
                        when: (!single).then(|| {
                            js.binary(
                                js.member(place.read(self), AdtField::Tag.as_str()),
                                BinaryOperator::StrictEquality,
                                js.string(&declared.name),
                            )
                        }),
                        parts: declared
                            .fields
                            .iter()
                            .enumerate()
                            .filter_map(|(field, declared)| {
                                let key = self.naming.fields.get(&(*symbol, variant, field))?;
                                Some((
                                    PartStep::Field { variant, field },
                                    place.clone().field(key),
                                    adt.field_type(&declared.ty, arguments, constants),
                                ))
                            })
                            .collect(),
                    })
                    .collect()
            }
            // A tagged enum holds its value in the variants that hold one.
            Type::Std(std_type @ (StdType::Poll | StdType::Bound | StdType::Cow), arguments) => {
                arguments
                    .get(TaggedVariant::held_argument(*std_type))
                    .map(|value| Parts {
                        when: Some(self.tagged_holding(&|| place.read(self), *std_type)),
                        parts: vec![(
                            PartStep::Payload(StdPayload::Tagged),
                            place.clone().index(PatternIndex::Number(0)),
                            value.clone(),
                        )],
                    })
                    .into_iter()
                    .collect()
            }
            // An entry's variant holds the entry itself, occupied or vacant.
            Type::Std(StdType::HashEntry(EntryVariant::Entry), arguments) => self.entry_parts(
                CollectionKind::HashMap,
                StdType::HashEntry,
                arguments,
                place,
            ),
            Type::Std(StdType::BTreeEntry(EntryVariant::Entry), arguments) => self.entry_parts(
                CollectionKind::BTreeMap,
                StdType::BTreeEntry,
                arguments,
                place,
            ),
            // `Reverse` holds its value, and a range its two ends.
            Type::Std(StdType::Reverse, arguments) => {
                self.std_field_parts(&[StdField::ReverseValue], arguments, place)
            }
            Type::Std(StdType::AssertUnwindSafe, arguments) => {
                self.std_field_parts(&[StdField::AssertUnwindSafeValue], arguments, place)
            }
            Type::Std(StdType::Range, arguments) => self.std_field_parts(
                &[StdField::RangeStart, StdField::RangeEnd],
                arguments,
                place,
            ),
            // An output and a child hold each public field by its name; the rest of a child is
            // its process, which nothing drops.
            Type::Std(StdType::Process(held), _) => {
                let fields = StdField::process_fields(*held);
                (!fields.is_empty())
                    .then(|| Parts {
                        when: None,
                        parts: fields
                            .iter()
                            .filter_map(|field| {
                                Some((
                                    PartStep::StdField(*field),
                                    place.clone().field(std_field_member(*field)?),
                                    field.process_type()?,
                                ))
                            })
                            .collect(),
                    })
                    .into_iter()
                    .collect()
            }
            // A box is the value it holds, or the cell of it.
            Type::Std(StdType::Box, arguments) => {
                let place = if self.celled_box_type(ty) {
                    &place.clone().field(ReferenceField::Value.as_str())
                } else {
                    place
                };
                arguments
                    .first()
                    .map(|held| self.parts_of(held, place))
                    .unwrap_or_default()
            }
            Type::Std(StdType::Option, arguments) => arguments
                .first()
                .map(|payload| Parts {
                    when: Some(js.binary(
                        place.read(self),
                        BinaryOperator::StrictInequality,
                        js.null(),
                    )),
                    parts: vec![(
                        PartStep::Payload(StdPayload::Some),
                        place.clone().some_payload(payload.clone()),
                        payload.clone(),
                    )],
                })
                .into_iter()
                .collect(),
            Type::Std(StdType::Result | StdType::ControlFlow, arguments) => {
                let ok = js.member(place.read(self), ResultField::Ok.as_str());
                let variant = |payload, field: ResultField, when, ty: &Type| Parts {
                    when: Some(when),
                    parts: vec![(
                        PartStep::Payload(payload),
                        place.clone().field(field.as_str()),
                        ty.clone(),
                    )],
                };
                let mut variants = Vec::new();
                if let Some(value) = arguments.first() {
                    variants.push(variant(StdPayload::Ok, ResultField::Value, ok, value));
                }
                if let Some(error) = arguments.get(1) {
                    let failed = js.not(js.member(place.read(self), ResultField::Ok.as_str()));
                    variants.push(variant(StdPayload::Err, ResultField::Error, failed, error));
                }
                variants
            }
            Type::Unit
            | Type::Never
            | Type::Bool
            | Type::Char
            | Type::Str
            | Type::Int(_)
            | Type::Float(_)
            | Type::Reference { .. }
            | Type::RawPointer { .. }
            | Type::Array { .. }
            | Type::Slice(_)
            | Type::Function { .. }
            | Type::TraitObject(_)
            | Type::Host(_)
            | Type::Std(_, _)
            | Type::Parameter(_)
            | Type::Projection { .. } => Vec::new(),
        }
    }

    /// The parts of a struct of the standard library's whose `fields` are each of the type it
    /// holds, its first argument.
    fn std_field_parts(
        &self,
        fields: &[StdField],
        arguments: &[Type],
        place: &PatternPlace,
    ) -> Vec<Parts<'a>> {
        let Some(held) = arguments.first() else {
            return Vec::new();
        };
        vec![Parts {
            when: None,
            parts: fields
                .iter()
                .map(|field| {
                    let part = match std_field_member(*field) {
                        Some(member) => place.clone().field(member),
                        None => place.clone(),
                    };
                    (PartStep::StdField(*field), part, held.clone())
                })
                .collect(),
        }]
    }

    /// The type of the part of a value of type `ty` that `path` leads to.
    pub(super) fn part_type(&self, ty: &Type, path: &[PartStep]) -> Option<Type> {
        let Some((step, rest)) = path.split_first() else {
            return Some(ty.clone());
        };
        if let (Type::Array { element, .. }, PartStep::Element(_)) = (ty, step) {
            return self.part_type(element, rest);
        }
        let (_, _, part) = self
            .parts_of(ty, &PatternPlace::Local(String::new()))
            .into_iter()
            .flat_map(|group| group.parts)
            .find(|(candidate, _, _)| candidate == step)?;
        self.part_type(&part, rest)
    }
}
