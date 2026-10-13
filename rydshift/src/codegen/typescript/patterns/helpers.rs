//! Shared pattern expressions.

use oxc_ast::ast::{Expression as JsExpression, LogicalOperator};

use super::super::TsCodegen;
use super::super::runtime::{CharMethod, RuntimeValue};
use crate::ir::types::Type;

impl<'a> TsCodegen<'_, 'a> {
    pub(in crate::codegen::typescript) fn conjunction(
        &self,
        conditions: impl IntoIterator<Item = JsExpression<'a>>,
    ) -> JsExpression<'a> {
        conditions
            .into_iter()
            .fold(self.js.bool(true), |left, right| {
                self.js.logical(left, LogicalOperator::And, right)
            })
    }

    pub(in crate::codegen::typescript) fn comparable_pattern_value(
        &self,
        value: JsExpression<'a>,
        ty: &Type,
    ) -> JsExpression<'a> {
        if matches!(ty.peel_references(), Type::Char) {
            self.js.call(
                self.runtime_member(RuntimeValue::Char, CharMethod::ToU32.as_str()),
                [value],
            )
        } else {
            value
        }
    }
}
