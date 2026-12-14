//! Shared pattern expressions.

use oxc_ast::ast::{Expression as JsExpression, LogicalOperator};
use rydshift_ir::pattern::{BindingRead, Pattern};
use rydshift_ir::types::Type;

use super::super::TsCodegen;
use super::super::runtime::RuntimeValue;
use super::super::runtime::scalars::CharMethod;

impl<'a> TsCodegen<'_, 'a> {
    pub(crate) fn conjunction(
        &self,
        conditions: impl IntoIterator<Item = JsExpression<'a>>,
    ) -> JsExpression<'a> {
        conditions
            .into_iter()
            .fold(self.js.bool(true), |left, right| {
                self.js.logical(left, LogicalOperator::And, right)
            })
    }

    /// Whether any of `conditions` holds; none hold of none.
    pub(crate) fn disjunction(
        &self,
        conditions: impl IntoIterator<Item = JsExpression<'a>>,
    ) -> JsExpression<'a> {
        let mut conditions = conditions.into_iter();
        let Some(first) = conditions.next() else {
            return self.js.bool(false);
        };
        conditions.fold(first, |left, right| {
            self.js.logical(left, LogicalOperator::Or, right)
        })
    }

    pub(crate) fn comparable_pattern_value(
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

/// Whether matching `pattern` moves anything out of the value it matches.
pub(super) fn moves_out(pattern: &Pattern) -> bool {
    match pattern {
        Pattern::Binding { read, .. } => {
            matches!(read, BindingRead::Move | BindingRead::Relocated(_))
        }
        Pattern::BindingAt { read, pattern, .. } => {
            matches!(read, BindingRead::Move | BindingRead::Relocated(_)) || moves_out(pattern)
        }
        Pattern::Deref { pattern, .. } | Pattern::DerefCall { pattern, .. } => moves_out(pattern),
        Pattern::Or { alternatives, .. } => alternatives.iter().any(moves_out),
        Pattern::Tuple(fields) | Pattern::Adt { fields, .. } | Pattern::StdAdt { fields, .. } => {
            fields.iter().any(|(_, field)| moves_out(field))
        }
        Pattern::Slice {
            prefix,
            rest,
            suffix,
            ..
        } => {
            prefix.iter().chain(suffix).any(moves_out)
                || rest.as_ref().is_some_and(|rest| moves_out(&rest.pattern))
        }
        Pattern::Wildcard | Pattern::Never | Pattern::Literal { .. } | Pattern::Range { .. } => {
            false
        }
    }
}
