//! The conditions of patterns of the standard library's enums, and of a map's entry.

use oxc_ast::ast::{BinaryOperator, Expression as JsExpression};
use rydshift_ir::constructor::StdConstructor;
use rydshift_ir::expression::StdField;
use rydshift_ir::pattern::Pattern;
use rydshift_ir::std_item::collection::CollectionKind;
use rydshift_ir::types::Type;

use super::super::TsCodegen;
use super::super::calls::collections::collection_namespace;
use super::super::place::{PatternIndex, PatternPlace};
use super::super::runtime::RuntimeValue;
use super::super::runtime::atomic::AtomicOrderingMember;
use super::super::runtime::collection::CollectionMethod;
use super::super::runtime::format_spec::AlignmentName;
use super::super::runtime::javascript::{AdtField, ResultField, std_field_member};
use super::super::runtime::ordering::OrderingMember;
use super::super::runtime::records::AssertKind;

impl<'a> TsCodegen<'_, 'a> {
    pub(super) fn std_pattern_conditions(
        &self,
        constructor: StdConstructor,
        fields: &[(usize, Pattern)],
        ty: &Type,
        place: &PatternPlace,
    ) -> JsExpression<'a> {
        let mut conditions = Vec::new();
        let held = match constructor {
            StdConstructor::ResultOk | StdConstructor::ResultErr | StdConstructor::Tagged(_) => {
                Some(self.held_variant(place, ty, fields, &mut conditions))
            }
            StdConstructor::OptionNone
            | StdConstructor::OptionSome
            | StdConstructor::OrderingLess
            | StdConstructor::OrderingEqual
            | StdConstructor::OrderingGreater
            | StdConstructor::AssertEq
            | StdConstructor::AssertNe
            | StdConstructor::AssertMatch
            | StdConstructor::Reverse
            | StdConstructor::SendError
            | StdConstructor::Process(_)
            | StdConstructor::AssertUnwindSafe
            | StdConstructor::Wrapping
            | StdConstructor::Saturating
            | StdConstructor::RangeFull
            | StdConstructor::PhantomData
            | StdConstructor::FmtError
            | StdConstructor::Alignment(_)
            | StdConstructor::EntryOccupied(_)
            | StdConstructor::EntryVacant(_)
            | StdConstructor::AtomicOrdering(_)
            | StdConstructor::MulticastScope(_)
            | StdConstructor::IoErrorKind(_)
            | StdConstructor::FpCategory(_)
            | StdConstructor::IntErrorKind(_)
            | StdConstructor::Delimiter(_)
            | StdConstructor::Spacing(_) => None,
        };
        let place = held.as_ref().unwrap_or(place);
        conditions.push(self.std_variant_condition(constructor, place));
        for (index, pattern) in fields {
            if matches!(pattern, Pattern::Tuple(fields) if fields.is_empty()) {
                continue;
            }
            let payload = match constructor {
                StdConstructor::OptionSome => {
                    let Type::Std(_, arguments) = ty else {
                        continue;
                    };
                    let Some(payload_ty) = arguments.first() else {
                        continue;
                    };
                    place.clone().some_payload(payload_ty.clone())
                }
                StdConstructor::ResultOk => place.clone().field(ResultField::Value.as_str()),
                StdConstructor::ResultErr => place.clone().field(ResultField::Error.as_str()),
                // A `SendError` comes only of a channel, which TypeScript rejects where it is
                // made; it is a struct of its one field as a `Reverse` is.
                StdConstructor::Reverse | StdConstructor::SendError => {
                    place.clone().index(PatternIndex::Number(0))
                }
                StdConstructor::AssertUnwindSafe => place.clone().index(PatternIndex::Number(0)),
                // Each is the integer it holds.
                StdConstructor::Wrapping | StdConstructor::Saturating => place.clone(),
                // A tagged variant holds what it holds at `0` and on.
                StdConstructor::Tagged(_) => place.clone().index(PatternIndex::Number(*index)),
                // The entry a variant holds is the entry itself.
                StdConstructor::EntryOccupied(_) | StdConstructor::EntryVacant(_) => place.clone(),
                // An output and a child hold each field by its name.
                StdConstructor::Process(held) => {
                    match StdField::of_process(held, *index).and_then(std_field_member) {
                        Some(member) => place.clone().field(member),
                        None => continue,
                    }
                }
                StdConstructor::OptionNone
                | StdConstructor::OrderingLess
                | StdConstructor::OrderingEqual
                | StdConstructor::OrderingGreater
                | StdConstructor::Alignment(_)
                | StdConstructor::AssertEq
                | StdConstructor::AssertNe
                | StdConstructor::AssertMatch
                | StdConstructor::RangeFull
                | StdConstructor::PhantomData
                | StdConstructor::FmtError
                | StdConstructor::AtomicOrdering(_)
                | StdConstructor::MulticastScope(_)
                | StdConstructor::IoErrorKind(_)
                | StdConstructor::FpCategory(_)
                | StdConstructor::IntErrorKind(_)
                | StdConstructor::Delimiter(_)
                | StdConstructor::Spacing(_) => continue,
            };
            conditions.push(self.pattern_place_condition(pattern, &payload));
        }
        self.conjunction(conditions)
    }

    fn std_variant_condition(
        &self,
        constructor: StdConstructor,
        place: &PatternPlace,
    ) -> JsExpression<'a> {
        let js = &self.js;
        match constructor {
            StdConstructor::OptionNone => {
                js.binary(place.read(self), BinaryOperator::StrictEquality, js.null())
            }
            StdConstructor::OptionSome => js.binary(
                place.read(self),
                BinaryOperator::StrictInequality,
                js.null(),
            ),
            StdConstructor::ResultOk => js.member(place.read(self), ResultField::Ok.as_str()),
            StdConstructor::ResultErr => {
                js.not(js.member(place.read(self), ResultField::Ok.as_str()))
            }
            StdConstructor::OrderingLess
            | StdConstructor::OrderingEqual
            | StdConstructor::OrderingGreater => {
                let member = match constructor {
                    StdConstructor::OrderingLess => OrderingMember::Less,
                    StdConstructor::OrderingEqual => OrderingMember::Equal,
                    StdConstructor::OrderingGreater => OrderingMember::Greater,
                    StdConstructor::OptionNone
                    | StdConstructor::OptionSome
                    | StdConstructor::ResultOk
                    | StdConstructor::ResultErr
                    | StdConstructor::AssertEq
                    | StdConstructor::AssertNe
                    | StdConstructor::AssertMatch
                    | StdConstructor::Reverse
                    | StdConstructor::SendError
                    | StdConstructor::Process(_)
                    | StdConstructor::AssertUnwindSafe
                    | StdConstructor::Wrapping
                    | StdConstructor::Saturating
                    | StdConstructor::RangeFull
                    | StdConstructor::PhantomData
                    | StdConstructor::FmtError
                    | StdConstructor::Tagged(_)
                    | StdConstructor::Alignment(_)
                    | StdConstructor::EntryOccupied(_)
                    | StdConstructor::EntryVacant(_)
                    | StdConstructor::AtomicOrdering(_)
                    | StdConstructor::MulticastScope(_)
                    | StdConstructor::IoErrorKind(_)
                    | StdConstructor::FpCategory(_)
                    | StdConstructor::IntErrorKind(_)
                    | StdConstructor::Delimiter(_)
                    | StdConstructor::Spacing(_) => return js.bool(false),
                };
                js.binary(
                    place.read(self),
                    BinaryOperator::StrictEquality,
                    self.runtime_member(RuntimeValue::Ordering, member.as_str()),
                )
            }
            StdConstructor::Alignment(align) => js.binary(
                place.read(self),
                BinaryOperator::StrictEquality,
                js.string(AlignmentName::of(align).as_str()),
            ),
            StdConstructor::AssertEq => js.binary(
                place.read(self),
                BinaryOperator::StrictEquality,
                js.string(AssertKind::Eq.as_str()),
            ),
            StdConstructor::AssertNe => js.binary(
                place.read(self),
                BinaryOperator::StrictEquality,
                js.string(AssertKind::Ne.as_str()),
            ),
            StdConstructor::AssertMatch => js.binary(
                place.read(self),
                BinaryOperator::StrictEquality,
                js.string(AssertKind::Match.as_str()),
            ),
            StdConstructor::Reverse
            | StdConstructor::SendError
            | StdConstructor::Process(_)
            | StdConstructor::AssertUnwindSafe
            | StdConstructor::Wrapping
            | StdConstructor::Saturating => js.bool(true),
            StdConstructor::RangeFull | StdConstructor::PhantomData | StdConstructor::FmtError => {
                js.bool(true)
            }
            StdConstructor::EntryOccupied(map) => self.entry_occupied(map, place),
            StdConstructor::EntryVacant(map) => js.not(self.entry_occupied(map, place)),
            StdConstructor::Tagged(variant) => js.binary(
                js.member(place.read(self), AdtField::Tag.as_str()),
                BinaryOperator::StrictEquality,
                js.string(variant.tag()),
            ),
            StdConstructor::AtomicOrdering(ordering) => js.binary(
                place.read(self),
                BinaryOperator::StrictEquality,
                self.runtime_member(
                    RuntimeValue::AtomicOrdering,
                    AtomicOrderingMember::of(ordering).as_str(),
                ),
            ),
            StdConstructor::IoErrorKind(kind) => js.binary(
                place.read(self),
                BinaryOperator::StrictEquality,
                js.string(kind.name()),
            ),
            StdConstructor::FpCategory(category) => js.binary(
                place.read(self),
                BinaryOperator::StrictEquality,
                js.string(category.name()),
            ),
            StdConstructor::IntErrorKind(kind) => js.binary(
                place.read(self),
                BinaryOperator::StrictEquality,
                js.string(kind.name()),
            ),
            StdConstructor::Delimiter(delimiter) => js.binary(
                place.read(self),
                BinaryOperator::StrictEquality,
                js.string(delimiter.name()),
            ),
            StdConstructor::Spacing(spacing) => js.binary(
                place.read(self),
                BinaryOperator::StrictEquality,
                js.string(spacing.name()),
            ),
            StdConstructor::MulticastScope(scope) => js.binary(
                place.read(self),
                BinaryOperator::StrictEquality,
                js.number(f64::from(scope.discriminant())),
            ),
        }
    }

    /// Whether the entry of a map of `map` at `place` holds a pair.
    fn entry_occupied(&self, map: CollectionKind, place: &PatternPlace) -> JsExpression<'a> {
        self.js.call(
            self.runtime_member(
                collection_namespace(map),
                CollectionMethod::IsOccupied.as_str(),
            ),
            [place.read(self)],
        )
    }
}
