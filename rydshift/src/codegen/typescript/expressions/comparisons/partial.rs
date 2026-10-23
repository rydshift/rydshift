//! `PartialOrd` and `PartialEq` calls.

use oxc_ast::ast::{BinaryOperator, Expression as JsExpression};

use super::super::super::TsCodegen;
use super::super::super::runtime::RuntimeValue;
use super::super::super::runtime::ordering::{CmpRelation, TraitMethod};
use crate::ir::call::{Proof, TraitId};
use crate::ir::expression::Expression;
use crate::ir::std_item::StdTrait;
use crate::ir::std_item::cmp::CmpFunction;
use crate::ir::symbol::SpanId;
use crate::translation::Equality;

/// What `===` operator a comparison under `equality = "reference"` is.
fn identity(function: CmpFunction) -> BinaryOperator {
    if function == CmpFunction::PartialNe {
        BinaryOperator::StrictInequality
    } else {
        BinaryOperator::StrictEquality
    }
}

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
        // The relation is the type's own method when it has one, as Rust calls it.
        let relation = match function {
            CmpFunction::PartialLt => CmpRelation::Lt,
            CmpFunction::PartialLe => CmpRelation::Le,
            CmpFunction::PartialGt => CmpRelation::Gt,
            CmpFunction::PartialGe => CmpRelation::Ge,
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
        js.call(
            self.runtime_member(RuntimeValue::Cmp, relation.as_str()),
            [record, left, right],
        )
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
        if self.decided().equality == Equality::Reference {
            return js.binary(left, identity(function), right);
        }
        let Some(record) = self.comparison_record(impls, TraitId::Std(StdTrait::PartialEq), span)
        else {
            return js.undefined();
        };
        if function == CmpFunction::PartialEq {
            js.call(js.member(record, TraitMethod::Eq.as_str()), [left, right])
        } else {
            js.call(
                self.runtime_member(RuntimeValue::Cmp, CmpRelation::Ne.as_str()),
                [record, left, right],
            )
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
