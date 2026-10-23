//! Methods of the numeric types.

use oxc_ast::ast::Expression as JsExpression;

use super::super::TsCodegen;
use super::super::runtime::RuntimeValue;
use super::super::runtime::methods::member_case;
use crate::ir::std_item::num::{NumMethod, Numeric};
use crate::ir::symbol::SpanId;

/// The methods that inherit the crate's overflow checks, each with the one it is without them.
const WRAPPING: [(NumMethod, NumMethod); 3] = [
    (NumMethod::Pow, NumMethod::WrappingPow),
    (NumMethod::Abs, NumMethod::WrappingAbs),
    (NumMethod::NextPowerOfTwo, NumMethod::WrappingNextPowerOfTwo),
];

impl<'a> TsCodegen<'_, 'a> {
    /// The runtime function that is `method` of `numeric`: each numeric type has a namespace
    /// whose members are named as Rust names the methods.
    pub(in crate::codegen::typescript) fn numeric_member(
        &self,
        numeric: Numeric,
        method: NumMethod,
        span: SpanId,
    ) -> JsExpression<'a> {
        let namespace = match numeric {
            Numeric::Int(int) => RuntimeValue::of_int(int, self.krate.program.integers),
            Numeric::Float(float) => {
                if let Some(kernel) = self.kernel(float, method, span) {
                    return kernel;
                }
                RuntimeValue::of_float(float)
            }
        };
        // These inherit the crate's overflow checks: without them, they wrap.
        let wraps = matches!(numeric, Numeric::Int(_)) && !self.decided().overflow.checks();
        let method = WRAPPING
            .iter()
            .find(|(checked, _)| wraps && *checked == method)
            .map_or(method, |(_, wrapping)| *wrapping);
        self.runtime_member(namespace, &member_case(method.name()))
    }
}
