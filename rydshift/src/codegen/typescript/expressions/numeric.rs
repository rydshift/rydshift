//! Methods of the numeric types.

use oxc_ast::ast::Expression as JsExpression;

use super::super::TsCodegen;
use super::super::runtime::RuntimeValue;
use super::super::runtime::methods::member_case;
use crate::ir::operator::Overflow;
use crate::ir::std_item::num::{NumMethod, Numeric};

impl<'a> TsCodegen<'_, 'a> {
    /// The runtime function that is `method` of `numeric`: each numeric type has a namespace
    /// whose members are named as Rust names the methods.
    pub(in crate::codegen::typescript) fn numeric_member(
        &self,
        numeric: Numeric,
        method: NumMethod,
    ) -> JsExpression<'a> {
        let namespace = match numeric {
            Numeric::Int(int) => RuntimeValue::of_int(int, self.krate.program.pointer_sized),
            Numeric::Float(float) => RuntimeValue::of_float(float),
        };
        // These inherit the crate's overflow checks: without them, they wrap.
        let method = match (numeric, self.decided().overflow, method) {
            (Numeric::Int(_), Overflow::Wrapping, NumMethod::Pow) => NumMethod::WrappingPow,
            (Numeric::Int(_), Overflow::Wrapping, NumMethod::Abs) => NumMethod::WrappingAbs,
            (Numeric::Int(_), Overflow::Wrapping, NumMethod::NextPowerOfTwo) => {
                NumMethod::WrappingNextPowerOfTwo
            }
            _ => method,
        };
        self.runtime_member(namespace, &member_case(method.name()))
    }
}
