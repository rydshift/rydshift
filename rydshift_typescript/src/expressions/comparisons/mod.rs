//! Comparison operations whose Rust ordering differs from JavaScript's.

mod discriminant;
mod ordering;
mod partial;

use oxc_ast::ast::Expression as JsExpression;
use rydshift_ir::call::{Proof, TraitId};
use rydshift_ir::expression::Expression;
use rydshift_ir::std_item::cmp::CmpFunction;
use rydshift_ir::symbol::{CallerLocation, SpanId};

use super::super::TsCodegen;
use super::super::runtime::ordering::OrderingMethod;

/// The proofs a comparison is handed, and the location it hands a record's method that an impl
/// may track its caller by.
#[derive(Clone, Copy)]
pub(crate) struct ComparisonCall<'c> {
    pub impls: &'c [Proof],
    pub caller: Option<CallerLocation>,
    pub site: Option<CallerLocation>,
}

impl<'a> TsCodegen<'_, 'a> {
    pub(crate) fn comparison_std_call(
        &self,
        function: CmpFunction,
        call: ComparisonCall<'_>,
        arguments: &[&Expression],
        values: std::vec::IntoIter<JsExpression<'a>>,
        span: SpanId,
    ) -> JsExpression<'a> {
        let impls = call.impls;
        match function {
            CmpFunction::DiscriminantValue => self.discriminant_value(arguments, values, span),
            CmpFunction::OrderingThen => self.ordering_then(values),
            CmpFunction::OrderingThenWith => self.ordering_then_with(values),
            CmpFunction::OrderingReverse => self.ordering_reverse(values),
            CmpFunction::OrderingIsLt => self.ordering_predicate(OrderingMethod::IsLt, values),
            CmpFunction::OrderingIsLe => self.ordering_predicate(OrderingMethod::IsLe, values),
            CmpFunction::OrderingIsGt => self.ordering_predicate(OrderingMethod::IsGt, values),
            CmpFunction::OrderingIsGe => self.ordering_predicate(OrderingMethod::IsGe, values),
            CmpFunction::OrderingIsEq => self.ordering_predicate(OrderingMethod::IsEq, values),
            CmpFunction::OrderingIsNe => self.ordering_predicate(OrderingMethod::IsNe, values),
            CmpFunction::Max
            | CmpFunction::Min
            | CmpFunction::MinMethod
            | CmpFunction::MaxMethod
            | CmpFunction::Clamp => self.ord_choice(function, call, arguments, values, span),
            CmpFunction::PartialLt
            | CmpFunction::PartialLe
            | CmpFunction::PartialGt
            | CmpFunction::PartialGe => self.partial_ord(function, call, arguments, values, span),
            CmpFunction::PartialEq | CmpFunction::PartialNe => {
                self.partial_eq(function, call, arguments, values, span)
            }
            CmpFunction::PartialCmp => self.partial_cmp(call, arguments, values, span),
            CmpFunction::AssertReceiverIsTotalEq => {
                self.assert_receiver_is_total_eq(impls, values, span)
            }
            CmpFunction::OrdCmp => self.ord_cmp(impls, arguments, values, span),
        }
    }

    /// The location a comparison hands the record of `trait_id`'s method, where it hands one.
    fn comparison_location(
        &self,
        call: ComparisonCall<'_>,
        trait_id: TraitId,
        span: SpanId,
    ) -> Option<JsExpression<'a>> {
        let proof = call
            .impls
            .iter()
            .find(|proof| proof.trait_ref.trait_id == trait_id)?;
        self.handed_caller(self.record_caller(proof, call.caller, call.site), span)
    }

    fn comparison_record(
        &self,
        impls: &[Proof],
        trait_id: TraitId,
        span: SpanId,
    ) -> Option<JsExpression<'a>> {
        let Some(proof) = impls
            .iter()
            .find(|proof| proof.trait_ref.trait_id == trait_id)
        else {
            self.rejected(span, "rydshift: comparison has no trait proof");
            return None;
        };
        let record = self.trait_record(proof, span);
        if record.is_none() {
            self.rejected(span, "rydshift: comparison proof has no runtime record");
        }
        record
    }
}
