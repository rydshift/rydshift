//! Comparison operations whose Rust ordering differs from JavaScript's.

mod discriminant;
mod ordering;
mod partial;

use oxc_ast::ast::Expression as JsExpression;

use super::super::TsCodegen;
use super::super::runtime::ordering::OrderingMethod;
use crate::ir::call::{Proof, TraitId};
use crate::ir::expression::Expression;
use crate::ir::std_item::cmp::CmpFunction;
use crate::ir::symbol::SpanId;

impl<'a> TsCodegen<'_, 'a> {
    pub(in crate::codegen::typescript) fn comparison_std_call(
        &self,
        function: CmpFunction,
        impls: &[Proof],
        arguments: &[&Expression],
        values: std::vec::IntoIter<JsExpression<'a>>,
        span: SpanId,
    ) -> JsExpression<'a> {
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
            CmpFunction::Max | CmpFunction::Min => {
                self.ord_bounds(function, impls, arguments, values, span)
            }
            CmpFunction::MinMethod | CmpFunction::MaxMethod | CmpFunction::Clamp => {
                self.ord_method(function, impls, arguments, values, span)
            }
            CmpFunction::PartialLt
            | CmpFunction::PartialLe
            | CmpFunction::PartialGt
            | CmpFunction::PartialGe => self.partial_ord(function, impls, arguments, values, span),
            CmpFunction::PartialEq | CmpFunction::PartialNe => {
                self.partial_eq(function, impls, arguments, values, span)
            }
            CmpFunction::PartialCmp => self.partial_cmp(impls, arguments, values, span),
            CmpFunction::OrdCmp => self.ord_cmp(impls, arguments, values, span),
        }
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
