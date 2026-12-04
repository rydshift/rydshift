//! `RangeBounds`: the two ends of a range. The runtime's functions that take a range read the
//! runtime's ranges as they are; anything else that gives ends, such as a pair of bounds, is
//! made one through the record of its impl.

use oxc_ast::ast::Expression as JsExpression;
use rydshift_ir::call::std_methods::RangeBoundsMethod;
use rydshift_ir::call::{Proof, TraitId};
use rydshift_ir::expression::Expression;
use rydshift_ir::std_item::{StdTrait, StdType};
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use super::super::TsCodegen;
use super::super::js::Param as JsParam;
use super::super::runtime::RuntimeValue;
use super::super::runtime::trait_records::TraitMethod;

/// A range a standard call takes by value, held where the call drops it once it returns: the
/// local that holds it, the flag set once it does, and its type.
pub(crate) struct ConsumedRange {
    held: String,
    live: String,
    ty: Type,
}

impl<'a> TsCodegen<'_, 'a> {
    /// A call of a method of `RangeBounds` through the record of the impl `proofs` begins with.
    /// `contains` is handed the `PartialOrd` of the start with the item and of the item with the
    /// end, then the `PartialEq` of each, which follow: the trait's own reads the first two, and
    /// an impl's own takes them all.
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
                let comparisons: Option<Vec<_>> = proofs.get(1..5).and_then(|compared| {
                    compared
                        .iter()
                        .map(|proof| self.trait_record(proof, span))
                        .collect()
                });
                let (Some(item), Some(comparisons)) = (values.next(), comparisons) else {
                    return self.rejected(span, "rydshift: `contains` without its comparisons");
                };
                return self.js.call(
                    self.runtime_member(RuntimeValue::Bound, "contains"),
                    [range, record, item].into_iter().chain(comparisons),
                );
            }
        };
        self.js.call(self.js.member(record, ends.as_str()), [range])
    }

    /// The record of a standard impl of `RangeBounds`: of the runtime's ranges, of a pair of
    /// bounds, and of a borrow of a range, which is the range it borrows.
    pub(crate) fn range_bounds_record(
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
    pub(crate) fn range_of_bounds(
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
        let ends = proof.trait_ref.types().next().cloned();
        let ty = Type::Std(StdType::Range, ends.into_iter().collect());
        self.runtime_index(range, &ty)
    }

    /// `value`, of `ty`, a range the standard call being lowered takes by value: one with glue is
    /// held in a local the call drops once it returns, as Rust's drops it at the end of the call.
    pub(crate) fn consumed_range(&self, value: JsExpression<'a>, ty: &Type) -> JsExpression<'a> {
        if !self.needs_drop(ty) || self.consumed_ranges.borrow().is_none() {
            return value;
        }
        let held = self.temp("consumed");
        let live = self.temp("consumedLive");
        self.push(
            self.js
                .let_decl(&held, Some(self.compile_type(ty)), None, false),
        );
        self.push(
            self.js
                .let_decl(&live, None, Some(self.js.bool(false)), false),
        );
        let made = self.js.sequence([
            self.js.assign(self.js.target_ident(&held), value),
            self.js
                .assign(self.js.target_ident(&live), self.js.bool(true)),
            self.js.ident(&held),
        ]);
        if let Some(open) = self.consumed_ranges.borrow_mut().as_mut() {
            open.push(ConsumedRange {
                held,
                live,
                ty: ty.clone(),
            });
        }
        made
    }

    /// `lower`, which lowers a standard call, with the ranges it takes by value dropped once
    /// the call returns, or as a panic of it unwinds.
    pub(crate) fn consuming_ranges(
        &self,
        lower: impl FnOnce() -> JsExpression<'a>,
    ) -> JsExpression<'a> {
        let outer = self.consumed_ranges.replace(Some(Vec::new()));
        let called = lower();
        let consumed = self.consumed_ranges.replace(outer).unwrap_or_default();
        let releases: Vec<_> = consumed
            .iter()
            .rev()
            .filter_map(|range| {
                let drop = self.drop_statement(&range.ty, self.js.ident(&range.held))?;
                Some(
                    self.js
                        .if_stmt(self.js.ident(&range.live), vec![drop], None),
                )
            })
            .collect();
        if releases.is_empty() {
            return called;
        }
        self.js.call(
            self.runtime_member(RuntimeValue::Bound, "consuming"),
            [
                self.js.arrow_expr(Vec::<JsParam<'a>>::new(), called),
                self.js.arrow(Vec::new(), None, releases),
            ],
        )
    }
}
