//! `Ord` and `Ordering` calls.

use oxc_ast::ast::Expression as JsExpression;
use rydshift_ir::call::{Proof, TraitId};
use rydshift_ir::expression::Expression;
use rydshift_ir::std_item::StdTrait;
use rydshift_ir::std_item::cmp::CmpFunction;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use super::super::super::TsCodegen;
use super::super::super::runtime::RuntimeValue;
use super::super::super::runtime::integer::IntMethod;
use super::super::super::runtime::ordering::{CmpChoice, OrderingMethod};
use super::super::super::runtime::trait_records::TraitMethod;
use super::ComparisonCall;

impl<'a> TsCodegen<'_, 'a> {
    pub(super) fn ordering_then(
        &self,
        values: std::vec::IntoIter<JsExpression<'a>>,
    ) -> JsExpression<'a> {
        self.js.call(
            self.runtime_member(RuntimeValue::Ordering, OrderingMethod::Then.as_str()),
            values,
        )
    }

    pub(super) fn ordering_then_with(
        &self,
        values: std::vec::IntoIter<JsExpression<'a>>,
    ) -> JsExpression<'a> {
        self.js.call(
            self.runtime_member(RuntimeValue::Ordering, OrderingMethod::ThenWith.as_str()),
            values,
        )
    }

    pub(super) fn ordering_reverse(
        &self,
        values: std::vec::IntoIter<JsExpression<'a>>,
    ) -> JsExpression<'a> {
        self.js.call(
            self.runtime_member(RuntimeValue::Ordering, OrderingMethod::Reverse.as_str()),
            values,
        )
    }

    pub(super) fn ordering_predicate(
        &self,
        method: OrderingMethod,
        values: std::vec::IntoIter<JsExpression<'a>>,
    ) -> JsExpression<'a> {
        self.js.call(
            self.runtime_member(RuntimeValue::Ordering, method.as_str()),
            values,
        )
    }

    /// `max`, `min` and `clamp` of `Ord`, and the free `max` and `min`. An integer's are its
    /// own; any other type's are the runtime's, which call the type's own where it has one and
    /// compare by `PartialOrd` as Rust's defaults do, dropping what they do not give back.
    pub(super) fn ord_choice(
        &self,
        function: CmpFunction,
        call: ComparisonCall<'_>,
        arguments: &[&Expression],
        values: std::vec::IntoIter<JsExpression<'a>>,
        span: SpanId,
    ) -> JsExpression<'a> {
        let impls = call.impls;
        let js = &self.js;
        let Some(receiver) = arguments.first() else {
            return self.rejected(span, "rydshift: an ordered choice without a value");
        };
        let choice = match function {
            CmpFunction::Max | CmpFunction::MaxMethod => CmpChoice::Max,
            CmpFunction::Min | CmpFunction::MinMethod => CmpChoice::Min,
            CmpFunction::Clamp => CmpChoice::Clamp,
            CmpFunction::PartialLt
            | CmpFunction::PartialLe
            | CmpFunction::PartialGt
            | CmpFunction::PartialGe
            | CmpFunction::PartialCmp
            | CmpFunction::PartialEq
            | CmpFunction::PartialNe
            | CmpFunction::AssertReceiverIsTotalEq
            | CmpFunction::OrdCmp
            | CmpFunction::OrderingThen
            | CmpFunction::OrderingThenWith
            | CmpFunction::OrderingReverse
            | CmpFunction::OrderingIsLt
            | CmpFunction::OrderingIsLe
            | CmpFunction::OrderingIsGt
            | CmpFunction::OrderingIsGe
            | CmpFunction::OrderingIsEq
            | CmpFunction::OrderingIsNe
            | CmpFunction::DiscriminantValue => {
                return self.rejected(span, "rydshift: a comparison used as an ordered choice");
            }
        };
        if let Type::Int(int) = receiver.ty.peel_references() {
            let method = match choice {
                CmpChoice::Max => IntMethod::Max,
                CmpChoice::Min => IntMethod::Min,
                CmpChoice::Clamp => IntMethod::Clamp,
            };
            return js.call(self.int_method(*int, method), values);
        }
        let (Some(ord), Some(order)) = (
            self.comparison_record(impls, TraitId::Std(StdTrait::Ord), span),
            self.comparison_record(impls, TraitId::Std(StdTrait::PartialOrd), span),
        ) else {
            return js.undefined();
        };
        let glue = self.drop_function(&receiver.ty);
        // `clamp` hands its location to an impl's own, which may track its caller.
        let location = if choice == CmpChoice::Clamp {
            self.comparison_location(call, TraitId::Std(StdTrait::Ord), span)
        } else {
            None
        };
        let glue = match (glue, &location) {
            (Some(glue), _) => Some(glue),
            (None, Some(_)) => Some(js.undefined()),
            (None, None) => None,
        };
        js.call(
            self.runtime_member(RuntimeValue::Cmp, choice.as_str()),
            values.chain([ord, order]).chain(glue).chain(location),
        )
    }

    pub(super) fn ord_cmp(
        &self,
        impls: &[Proof],
        arguments: &[&Expression],
        values: std::vec::IntoIter<JsExpression<'a>>,
        span: SpanId,
    ) -> JsExpression<'a> {
        let js = &self.js;
        let Some(_) = arguments.first() else {
            return self.rejected(span, "rydshift: comparison without a receiver");
        };
        let Some(record) = self.comparison_record(impls, TraitId::Std(StdTrait::Ord), span) else {
            return js.undefined();
        };
        js.call(js.member(record, TraitMethod::Cmp.as_str()), values)
    }
}
