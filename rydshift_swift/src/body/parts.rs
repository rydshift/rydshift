//! Locals a part of which moves out on its own. Each such part with glue has a flag that says the
//! local still holds it, cleared where the part moves, and the local's drop drops what it still
//! holds part by part, each part in the order Rust declares them, of the variant an enum is, and
//! an array's elements as Rust's drop elaboration orders them. A box is what it holds.

use rydshift_ir::adt::{AdtKind, Variant};
use rydshift_ir::body::{MoveSite, PartStep, StdPayload};
use rydshift_ir::constructor::TaggedVariant;
use rydshift_ir::expression::StdField;
use rydshift_ir::std_item::collection::CollectionKind;
use rydshift_ir::std_item::{EntryVariant, StdType};
use rydshift_ir::symbol::{LocalId, SpanId};
use rydshift_ir::types::{ArrayLength, Type};

use super::Lowering;
use super::adts::standard::{entry_held, std_field_member};
use super::expressions::tuple_field;
use crate::drops::drop_each;
use crate::items::adts::field_name;
use crate::runtime::Runtime;
use crate::swift::{Expression as SwiftExpression, Literal, Statement, Type as SwiftType};

/// The flag of a part of a local, by the local and the part's path.
pub(super) type PartFlag = ((LocalId, Vec<PartStep>), String);

impl Lowering<'_, '_> {
    /// What a box holds at its `value`: a box of a function is the function's `Owning`.
    fn box_held<'ty>(&self, ty: &'ty Type) -> Option<&'ty Type> {
        if let Type::Std(StdType::Box, arguments) = ty {
            arguments
                .first()
                .filter(|held| self.module.callable_signature(held).is_none())
        } else {
            None
        }
    }

    /// Declares in `out` a flag of each part of `local`, of `ty`, that moves out on its own and
    /// has glue, which says the local still holds it, and gives the flags by their parts.
    pub(super) fn declare_part_flags(
        &mut self,
        local: LocalId,
        ty: &Type,
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<Vec<PartFlag>> {
        let mut flags = Vec::new();
        for path in self.body.moved_parts(local) {
            let part = self.part_type(ty, path, span)?;
            if !self.module.has_glue(&part, span)? {
                continue;
            }
            let flag = self.fresh("holds_part");
            out.push(Statement::Var {
                name: flag.clone(),
                ty: Some(SwiftType::named("Swift", &["Bool"])),
                value: Some(SwiftExpression::Literal(Literal::Bool(true))),
            });
            flags.push(((local, path.to_vec()), flag));
        }
        Some(flags)
    }

    /// Clears the flag of each part that moves out at `site`.
    pub(crate) fn mark_moved_parts(
        &mut self,
        site: MoveSite,
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<()> {
        for moved in self.body.partial_moves_at(site) {
            let Some(flag) = self
                .part_flags
                .get(&(moved.local, moved.path.clone()))
                .cloned()
            else {
                continue;
            };
            let cleared = Statement::Assign {
                target: SwiftExpression::Name(flag),
                value: SwiftExpression::Literal(Literal::Bool(false)),
            };
            if moved.through.is_empty() {
                out.push(cleared);
                continue;
            }
            // It moved only where the alternatives it moves through are those that matched.
            out.push(Statement::If {
                condition: self.chosen_through(&moved.through, span)?,
                then: vec![cleared],
                otherwise: None,
            });
        }
        Some(())
    }

    /// The drop of what `local`, whose value of `ty` `value` is, still holds: the whole value, or
    /// where a part of it moves out on its own, each part it still holds.
    pub(super) fn local_drop(
        &self,
        local: LocalId,
        ty: &Type,
        value: SwiftExpression,
        span: SpanId,
    ) -> Option<Vec<Statement>> {
        self.part_drops(local, &mut Vec::new(), ty, value, span)
    }

    pub(super) fn part_drops(
        &self,
        local: LocalId,
        path: &mut Vec<PartStep>,
        ty: &Type,
        value: SwiftExpression,
        span: SpanId,
    ) -> Option<Vec<Statement>> {
        if let Some(held) = self.box_held(ty) {
            return self.part_drops(local, path, held, value.member("value"), span);
        }
        let moves_inside = self.part_flags.keys().any(|(owner, flagged)| {
            *owner == local && flagged.len() > path.len() && flagged.starts_with(path)
        });
        let drops = if moves_inside && let Type::Array { element, length } = ty {
            self.element_drops(local, path, element, length, &value, span)?
        } else if moves_inside {
            let mut cases = Vec::new();
            for case in self.parts(ty, &value, path.len(), span)? {
                let mut each = Vec::new();
                for (step, part, read) in case.fields {
                    path.push(step);
                    each.push(self.part_drops(local, path, &part, read, span)?);
                    path.pop();
                }
                let dropped = drop_each(each);
                match case.variant {
                    None => cases.extend(dropped),
                    Some(_) if dropped.is_empty() => {}
                    Some((name, bindings)) => cases.push(Statement::IfCase {
                        case: name,
                        bindings: bindings.into_iter().map(Some).collect(),
                        value: value.clone(),
                        then: dropped,
                    }),
                }
            }
            cases
        } else {
            self.module.drop_value(ty, value, span)?
        };
        let own = self.part_flags.get(&(local, path.clone()));
        Some(match own {
            Some(flag) if !drops.is_empty() => vec![Statement::If {
                condition: Runtime::Live
                    .value()
                    .member("holds")
                    .call(vec![SwiftExpression::name(flag)]),
                then: drops,
                otherwise: None,
            }],
            Some(_) | None => drops,
        })
    }

    /// The drop of what the array `value`, the part of `local` at `path`, still holds, in the
    /// order Rust's drop elaboration gives: each run of elements no part of which moves, its
    /// elements in order, and each element a part of which moves, from the last to the first.
    fn element_drops(
        &self,
        local: LocalId,
        path: &mut Vec<PartStep>,
        element: &Type,
        length: &ArrayLength,
        value: &SwiftExpression,
        span: SpanId,
    ) -> Option<Vec<Statement>> {
        let ArrayLength::Constant(length) = length else {
            return self.module.unsupported(
                Some(span),
                "a part moved out of an array of a generic length",
            );
        };
        let Ok(length) = usize::try_from(*length) else {
            return self
                .module
                .unsupported(Some(span), "a part moved out of an array of this length");
        };
        let moved = self.body.moved_parts(local);
        let depth = path.len();
        let kept = |index: usize| {
            moved.iter().any(|part| {
                part.starts_with(path.as_slice())
                    && part.get(depth) == Some(&PartStep::Element(index))
            })
        };
        let mut runs = Vec::new();
        let mut start = 0;
        for index in 0..length {
            if kept(index) {
                runs.push(Run::Dropped(start..index));
                runs.push(Run::Kept(index));
                start = index.saturating_add(1);
            }
        }
        runs.push(Run::Dropped(start..length));
        let at = |index: usize| SwiftExpression::Subscript {
            base: Box::new(value.clone()),
            index: Box::new(SwiftExpression::index(index)),
        };
        let mut drops = Vec::new();
        for run in runs.into_iter().rev() {
            match run {
                Run::Kept(index) => {
                    path.push(PartStep::Element(index));
                    drops.push(self.part_drops(local, path, element, at(index), span)?);
                    path.pop();
                }
                Run::Dropped(elements) => {
                    for index in elements {
                        drops.push(self.module.drop_value(element, at(index), span)?);
                    }
                }
            }
        }
        Some(drop_each(drops))
    }

    /// The type of the part of a value of `ty` at `path`.
    fn part_type(&self, ty: &Type, path: &[PartStep], span: SpanId) -> Option<Type> {
        let Some((step, rest)) = path.split_first() else {
            return Some(ty.clone());
        };
        if let Some(held) = self.box_held(ty) {
            return self.part_type(held, path, span);
        }
        if let (Type::Array { element, .. }, PartStep::Element(_)) = (ty, step) {
            return self.part_type(element, rest, span);
        }
        let placeholder = SwiftExpression::name("_");
        let part = self
            .parts(ty, &placeholder, 0, span)?
            .into_iter()
            .flat_map(|case| case.fields)
            .find(|(candidate, _, _)| candidate == step)
            .map(|(_, part, _)| part);
        let Some(part) = part else {
            return self
                .module
                .unsupported(Some(span), "a part moved out of a value of this type");
        };
        self.part_type(&part, rest, span)
    }

    /// What `value`, of `ty`, is made of, `depth` parts down: a tuple's fields, or a struct's, or
    /// an enum's variants, each with its fields, of one of the crate's or of the standard
    /// library's. A type of the crate's has no destructor of its own, since Rust moves nothing out
    /// of one that has.
    fn parts(
        &self,
        ty: &Type,
        value: &SwiftExpression,
        depth: usize,
        span: SpanId,
    ) -> Option<Vec<Case>> {
        let unsupported = || {
            self.module
                .unsupported(Some(span), "a part moved out of a value of this type")
        };
        let step = |variant: usize, field: usize| PartStep::Field { variant, field };
        // A variant's fields are read through what its case binds, each at its step.
        let case = |variant: usize, name: &str, fields: Vec<(PartStep, Type)>| {
            let bindings: Vec<String> = (0..fields.len())
                .map(|field| format!("part{depth}_{variant}_{field}"))
                .collect();
            Case {
                fields: fields
                    .into_iter()
                    .zip(&bindings)
                    .map(|((at, part), binding)| (at, part, SwiftExpression::name(binding)))
                    .collect(),
                variant: Some((name.to_owned(), bindings)),
            }
        };
        let payload = |at: StdPayload, part: Option<&Type>| -> Vec<(PartStep, Type)> {
            part.map(|part| (PartStep::Payload(at), part.clone()))
                .into_iter()
                .collect()
        };
        match ty {
            Type::Tuple(parts) => Some(vec![Case {
                variant: None,
                fields: parts
                    .iter()
                    .enumerate()
                    .map(|(index, part)| {
                        (
                            step(0, index),
                            part.clone(),
                            tuple_field(value.clone(), index, parts.len() == 1),
                        )
                    })
                    .collect(),
            }]),
            Type::Std(StdType::Option, arguments) => Some(vec![
                case(0, "none", Vec::new()),
                case(1, "some", payload(StdPayload::Some, arguments.first())),
            ]),
            Type::Std(StdType::Result, arguments) => Some(vec![
                case(0, "ok", payload(StdPayload::Ok, arguments.first())),
                case(1, "err", payload(StdPayload::Err, arguments.get(1))),
            ]),
            Type::Std(StdType::Reverse, arguments) => Some(vec![std_fields(
                &[StdField::ReverseValue],
                arguments,
                value,
            )]),
            Type::Std(StdType::AssertUnwindSafe, arguments) => Some(vec![Case {
                variant: None,
                fields: arguments
                    .first()
                    .map(|held| {
                        (
                            PartStep::StdField(StdField::AssertUnwindSafeValue),
                            held.clone(),
                            self.module.asserted_field(value.clone(), ty),
                        )
                    })
                    .into_iter()
                    .collect(),
            }]),
            // A range's ends are its fields, in the order Rust declares them.
            Type::Std(StdType::Range, arguments) => Some(vec![std_fields(
                &[StdField::RangeStart, StdField::RangeEnd],
                arguments,
                value,
            )]),
            Type::Std(StdType::RangeFrom, arguments) => {
                Some(vec![std_fields(&[StdField::RangeStart], arguments, value)])
            }
            Type::Std(StdType::RangeTo | StdType::RangeToInclusive, arguments) => {
                Some(vec![std_fields(&[StdField::RangeEnd], arguments, value)])
            }
            // The runtime's `Poll` names its cases in lower case.
            Type::Std(StdType::Poll, arguments) => Some(vec![
                case(0, "ready", payload(StdPayload::Tagged, arguments.first())),
                case(1, "pending", Vec::new()),
            ]),
            // The runtime's enum of a bound or a `Cow` names its cases by Rust's variants, each
            // that holds a value it drops holding it at one step.
            Type::Std(tagged @ (StdType::Bound | StdType::Cow), arguments) => {
                let held = arguments.get(TaggedVariant::held_argument(*tagged));
                Some(
                    TaggedVariant::holding(*tagged)
                        .iter()
                        .enumerate()
                        .map(|(index, variant)| {
                            case(index, variant.tag(), payload(StdPayload::Tagged, held))
                        })
                        .collect(),
                )
            }
            // An entry's variants hold the entry itself, whose drop drops the key only where it
            // is vacant.
            Type::Std(StdType::HashEntry(EntryVariant::Entry), arguments) => {
                Some(entry_parts(CollectionKind::HashMap, arguments, value))
            }
            Type::Std(StdType::BTreeEntry(EntryVariant::Entry), arguments) => {
                Some(entry_parts(CollectionKind::BTreeMap, arguments, value))
            }
            Type::Adt(symbol, arguments) => {
                let Some((adt, fields)) = self
                    .module
                    .context
                    .index
                    .adt(*symbol)
                    .and_then(|adt| Some((adt, adt.fields()?)))
                    .filter(|(adt, _)| adt.destructor.is_none())
                else {
                    return unsupported();
                };
                let types = |variant: &Variant| -> Vec<Type> {
                    variant
                        .fields
                        .iter()
                        .map(|field| adt.field_type(&field.ty, arguments))
                        .collect()
                };
                let steps = |index: usize, variant: &Variant| -> Vec<(PartStep, Type)> {
                    types(variant)
                        .into_iter()
                        .enumerate()
                        .map(|(field, part)| (step(index, field), part))
                        .collect()
                };
                Some(match fields.kind {
                    AdtKind::Struct => vec![Case {
                        variant: None,
                        fields: fields
                            .variants
                            .first()
                            .into_iter()
                            .flat_map(|variant| {
                                variant.fields.iter().enumerate().zip(types(variant))
                            })
                            .map(|((index, field), part)| {
                                (
                                    step(0, index),
                                    part,
                                    value.clone().member(&field_name(field, index)),
                                )
                            })
                            .collect(),
                    }],
                    AdtKind::Enum => fields
                        .variants
                        .iter()
                        .enumerate()
                        .map(|(index, variant)| case(index, &variant.name, steps(index, variant)))
                        .collect(),
                })
            }
            Type::Unit
            | Type::Never
            | Type::Bool
            | Type::Char
            | Type::Str
            | Type::Int(_)
            | Type::Float(_)
            | Type::Reference { .. }
            | Type::Slice(_)
            | Type::Array { .. }
            | Type::Std(..)
            | Type::Parameter(_)
            | Type::Projection { .. }
            | Type::TraitObject(_)
            | Type::Host(_)
            | Type::Function { .. } => unsupported(),
        }
    }
}

/// A stretch of an array's elements as its drop orders them: those no part of which moves,
/// dropped together, or one a part of which moves.
enum Run {
    Dropped(std::ops::Range<usize>),
    Kept(usize),
}

/// The fields `fields` of a struct of the standard library's, `value`, each of the type its one
/// argument is, read at its member.
fn std_fields(fields: &[StdField], arguments: &[Type], value: &SwiftExpression) -> Case {
    Case {
        variant: None,
        fields: arguments
            .first()
            .into_iter()
            .flat_map(|held| {
                fields.iter().filter_map(move |field| {
                    Some((
                        PartStep::StdField(*field),
                        held.clone(),
                        value.clone().member(std_field_member(*field)?),
                    ))
                })
            })
            .collect(),
    }
}

/// The parts of an entry: the entry each variant holds, read as the entry itself.
fn entry_parts(map: CollectionKind, arguments: &[Type], value: &SwiftExpression) -> Vec<Case> {
    let fields = [
        (StdPayload::Vacant, EntryVariant::Vacant),
        (StdPayload::Occupied, EntryVariant::Occupied),
    ]
    .into_iter()
    .filter_map(|(payload, variant)| {
        Some((
            PartStep::Payload(payload),
            entry_held(map, variant, arguments)?,
            value.clone(),
        ))
    })
    .collect();
    vec![Case {
        variant: None,
        fields,
    }]
}

/// A variant of what a value is made of: the case that matches it and the names it binds, where
/// the value is an enum, and each field, with its step, its type and how it is read.
struct Case {
    variant: Option<(String, Vec<String>)>,
    fields: Vec<(PartStep, Type, SwiftExpression)>,
}
