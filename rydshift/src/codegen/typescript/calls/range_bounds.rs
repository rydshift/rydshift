//! `RangeBounds`: the two ends of a range. The runtime's functions that take a range read the
//! runtime's ranges as they are; anything else that gives ends, such as a pair of bounds, is
//! made one through the record of its impl.

use oxc_ast::ast::Expression as JsExpression;

use super::super::TsCodegen;
use super::super::runtime::RuntimeValue;
use super::super::runtime::ordering::TraitMethod;
use crate::ir::call::{Proof, RangeBoundsMethod, TraitId};
use crate::ir::expression::Expression;
use crate::ir::std_item::{StdTrait, StdType};
use crate::ir::symbol::SpanId;
use crate::ir::types::Type;

impl<'a> TsCodegen<'_, 'a> {
    /// A call of a method of `RangeBounds` through the record of the impl `proofs` begins with.
    /// `contains` is the trait's own, handed the `PartialOrd` of the start with the item and of
    /// the item with the end, which follow.
    pub(super) fn range_bounds_call(
        &self,
        method: RangeBoundsMethod,
        proofs: &[Proof],
        arguments: &[&Expression],
        span: SpanId,
    ) -> JsExpression<'a> {
        let Some(record) = proofs
            .first()
            .and_then(|proof| self.trait_record(proof, span))
        else {
            return self.js.undefined();
        };
        let mut values = self.operands(arguments).into_iter();
        let Some(range) = values.next() else {
            return self.rejected(
                span,
                "rydshift: a method of `RangeBounds` without its range",
            );
        };
        let ends = match method {
            RangeBoundsMethod::StartBound => TraitMethod::StartBound,
            RangeBoundsMethod::EndBound => TraitMethod::EndBound,
            RangeBoundsMethod::Contains => {
                let (Some(item), Some(start), Some(end)) = (
                    values.next(),
                    proofs
                        .get(1)
                        .and_then(|proof| self.trait_record(proof, span)),
                    proofs
                        .get(2)
                        .and_then(|proof| self.trait_record(proof, span)),
                ) else {
                    return self.rejected(span, "rydshift: `contains` without its comparisons");
                };
                return self.js.call(
                    self.runtime_member(RuntimeValue::Bound, "contains"),
                    [range, record, item, start, end],
                );
            }
        };
        self.js.call(self.js.member(record, ends.as_str()), [range])
    }

    /// The record of a standard impl of `RangeBounds`: of the runtime's ranges, of a pair of
    /// bounds, and of a borrow of a range, which is the range it borrows.
    pub(in crate::codegen::typescript) fn range_bounds_record(
        &self,
        bound: &Proof,
        span: SpanId,
    ) -> Option<JsExpression<'a>> {
        let self_ty = &bound.trait_ref.self_ty;
        let member = if matches!(
            self_ty,
            Type::Std(
                StdType::Range
                    | StdType::RangeInclusive
                    | StdType::RangeFrom
                    | StdType::RangeTo
                    | StdType::RangeToInclusive
                    | StdType::RangeFull,
                _,
            )
        ) {
            "RangeRangeBounds"
        } else if let Type::Tuple(parts) = self_ty
            && parts.len() == 2
            && parts
                .iter()
                .all(|part| matches!(part.peel_references(), Type::Std(StdType::Bound, _)))
        {
            "PairRangeBounds"
        } else if let Type::Reference { .. } = self_ty {
            let borrowed = bound
                .nested
                .iter()
                .find(|nested| nested.trait_ref.trait_id == TraitId::Std(StdTrait::RangeBounds))?;
            return Some(self.js.call(
                self.runtime_member(RuntimeValue::Bound, "RefRangeBounds"),
                [self.trait_record(borrowed, span)?],
            ));
        } else {
            self.error(
                span,
                "rydshift: this impl of a standard trait is not generated",
            );
            return None;
        };
        Some(
            self.js
                .call(self.runtime_member(RuntimeValue::Bound, member), []),
        )
    }

    /// `value`, which the standard library takes as `impl RangeBounds`, as the runtime's range of
    /// the ends the record of `proof` gives.
    pub(in crate::codegen::typescript) fn range_of_bounds(
        &self,
        value: JsExpression<'a>,
        proof: &Proof,
        span: SpanId,
    ) -> JsExpression<'a> {
        let Some(record) = self.trait_record(proof, span) else {
            return self.js.undefined();
        };
        let range = self.js.call(
            self.runtime_member(RuntimeValue::Bound, "range"),
            [value, record],
        );
        // The standard library reads the ends of a range of `usize`s as numbers.
        let ends = proof.trait_ref.arguments.first().cloned();
        let ty = Type::Std(StdType::Range, ends.into_iter().collect());
        self.runtime_index(range, &ty)
    }
}
