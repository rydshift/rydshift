//! `PartialOrd` and `PartialEq` calls.

use oxc_ast::ast::{BinaryOperator, Expression as JsExpression, LogicalOperator};

use super::super::super::TsCodegen;
use super::super::super::runtime::ordering::{OrderingMember, TraitMethod};
use crate::ir::call::{Proof, TraitId};
use crate::ir::expression::Expression;
use crate::ir::std_item::StdTrait;
use crate::ir::std_item::cmp::CmpFunction;
use crate::ir::symbol::SpanId;

impl<'a> TsCodegen<'_, 'a> {
    pub(super) fn partial_ord(
        &self,
        function: CmpFunction,
        impls: &[Proof],
        arguments: &[&Expression],
        mut values: std::vec::IntoIter<JsExpression<'a>>,
        span: SpanId,
    ) -> JsExpression<'a> {
        let js = &self.js;
        let (Some(left), Some(right), Some(_)) = (values.next(), values.next(), arguments.first())
        else {
            return self.rejected(span, "rydshift: partial comparison without two operands");
        };
        let Some(record) = self.comparison_record(impls, TraitId::Std(StdTrait::PartialOrd), span)
        else {
            return js.undefined();
        };
        let ordering = js.call(
            js.member(record, TraitMethod::PartialCmp.as_str()),
            [left, right],
        );
        let name = self.temp("ordering");
        self.push(js.let_decl(&name, None, Some(ordering), true));
        let (expected, operator) = match function {
            CmpFunction::PartialLt => (OrderingMember::Less, BinaryOperator::StrictEquality),
            CmpFunction::PartialLe => (OrderingMember::Greater, BinaryOperator::StrictInequality),
            CmpFunction::PartialGt => (OrderingMember::Greater, BinaryOperator::StrictEquality),
            CmpFunction::PartialGe => (OrderingMember::Less, BinaryOperator::StrictInequality),
            CmpFunction::Max
            | CmpFunction::Min
            | CmpFunction::MinMethod
            | CmpFunction::MaxMethod
            | CmpFunction::Clamp
            | CmpFunction::PartialEq
            | CmpFunction::PartialNe
            | CmpFunction::PartialCmp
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
                return self.rejected(span, "rydshift: non-ordering comparison used as PartialOrd");
            }
        };
        let ordered = js.binary(js.ident(&name), BinaryOperator::StrictInequality, js.null());
        let relation = js.binary(js.ident(&name), operator, js.string(expected.as_str()));
        js.logical(ordered, LogicalOperator::And, relation)
    }

    pub(super) fn partial_eq(
        &self,
        function: CmpFunction,
        impls: &[Proof],
        arguments: &[&Expression],
        mut values: std::vec::IntoIter<JsExpression<'a>>,
        span: SpanId,
    ) -> JsExpression<'a> {
        let js = &self.js;
        let (Some(left), Some(right), Some(_)) = (values.next(), values.next(), arguments.first())
        else {
            return self.rejected(span, "rydshift: equality comparison without two operands");
        };
        let Some(record) = self.comparison_record(impls, TraitId::Std(StdTrait::PartialEq), span)
        else {
            return js.undefined();
        };
        let equal = js.call(js.member(record, TraitMethod::Eq.as_str()), [left, right]);
        if function == CmpFunction::PartialEq {
            equal
        } else {
            js.not(equal)
        }
    }

    pub(super) fn partial_cmp(
        &self,
        impls: &[Proof],
        arguments: &[&Expression],
        mut values: std::vec::IntoIter<JsExpression<'a>>,
        span: SpanId,
    ) -> JsExpression<'a> {
        let js = &self.js;
        let (Some(left), Some(right), Some(_)) = (values.next(), values.next(), arguments.first())
        else {
            return self.rejected(span, "rydshift: partial comparison without two operands");
        };
        let Some(record) = self.comparison_record(impls, TraitId::Std(StdTrait::PartialOrd), span)
        else {
            return js.undefined();
        };
        js.call(
            js.member(record, TraitMethod::PartialCmp.as_str()),
            [left, right],
        )
    }
}
