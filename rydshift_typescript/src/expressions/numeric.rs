//! Methods of the numeric types.

use oxc_ast::ast::Expression as JsExpression;
use rydshift_ir::std_item::num::{NumMethod, Numeric};
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use super::super::TsCodegen;
use super::super::runtime::RuntimeValue;
use super::super::runtime::methods::member_case;

impl<'a> TsCodegen<'_, 'a> {
    /// The call of `method` of `numeric` with `values`: the runtime's, or the cast it is.
    pub(crate) fn numeric_call(
        &self,
        numeric: Numeric,
        method: NumMethod,
        values: Vec<JsExpression<'a>>,
        span: SpanId,
    ) -> JsExpression<'a> {
        if let (Numeric::Int(int), NumMethod::CastSigned | NumMethod::CastUnsigned) =
            (numeric, method)
        {
            return match values.into_iter().next() {
                Some(value) => self.cast(
                    value,
                    &Type::Int(int),
                    &Type::Int(int.of_other_sign()),
                    span,
                ),
                None => self.rejected(span, "rydshift: a cast of an integer without it"),
            };
        }
        self.js
            .call(self.numeric_member(numeric, method, span), values)
    }

    /// The runtime function that is `method` of `numeric`: each numeric type has a namespace
    /// whose members are named as Rust names the methods.
    pub(crate) fn numeric_member(
        &self,
        numeric: Numeric,
        method: NumMethod,
        span: SpanId,
    ) -> JsExpression<'a> {
        let namespace = match numeric {
            Numeric::Int(int) => RuntimeValue::of_int(int, self.program.integers),
            Numeric::Float(float) => {
                if let Some(kernel) = self.kernel(float, method, span) {
                    return kernel;
                }
                RuntimeValue::of_float(float)
            }
        };
        let wraps = matches!(numeric, Numeric::Int(_)) && !self.decided().overflow.checks();
        let method = method
            .without_overflow_checks()
            .filter(|_| wraps)
            .unwrap_or(method);
        self.runtime_member(namespace, &member_case(method.name()))
    }
}

/// An integer literal as the number that holds it.
pub(crate) fn signed_number(magnitude: u128, negative: bool) -> f64 {
    let value = magnitude.to_string().parse::<f64>().unwrap_or_default();
    if negative { -value } else { value }
}
