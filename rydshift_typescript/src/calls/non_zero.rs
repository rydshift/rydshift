//! `num::NonZero`'s own functions. A `NonZero` is the integer it holds, as the program holds the
//! integer, so `get` gives the value as it is, and `new` and `TryFrom` give it where it is not
//! zero and what Rust's give of a zero otherwise: `None`, and `TryFromIntError(Zero)`.

use oxc_ast::ast::{BinaryOperator, Expression as JsExpression};
use rydshift_ir::expression::{Expression, Literal};
use rydshift_ir::std_item::non_zero::NonZeroFunction;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use super::super::TsCodegen;
use super::super::js::Param as JsParam;
use super::super::runtime::RuntimeValue;

/// What the runtime's `TryFromIntError` namespace makes an error with.
#[derive(Clone, Copy)]
enum TryFromIntErrorMember {
    /// The error of a zero a `NonZero` cannot hold.
    Zero,
}

impl TryFromIntErrorMember {
    const fn as_str(self) -> &'static str {
        match self {
            Self::Zero => "zero",
        }
    }
}

impl<'a> TsCodegen<'_, 'a> {
    /// `function` of the integer `arguments` holds, giving `output`. The value is read once, as
    /// the parameter of a function called where the call is, so it is evaluated where Rust
    /// evaluates it.
    pub(crate) fn non_zero_call(
        &self,
        function: NonZeroFunction,
        arguments: &[&Expression],
        output: &Type,
        span: SpanId,
        mut values: impl Iterator<Item = JsExpression<'a>>,
    ) -> JsExpression<'a> {
        let js = &self.js;
        let (Some(value), Some(argument)) = (values.next(), arguments.first()) else {
            return self.rejected(
                span,
                "rydshift: a function of `NonZero` without its integer",
            );
        };
        let parameter = "value";
        let held = || js.ident(parameter);
        let (when_held, when_zero) = match function {
            NonZeroFunction::Get => return value,
            NonZeroFunction::New => (held(), js.null()),
            NonZeroFunction::TryFrom => (
                js.call(self.runtime(RuntimeValue::Ok), [held()]),
                js.call(
                    self.runtime(RuntimeValue::Err),
                    [js.call(
                        self.runtime_member(
                            RuntimeValue::TryFromIntError,
                            TryFromIntErrorMember::Zero.as_str(),
                        ),
                        [],
                    )],
                ),
            ),
        };
        let zero = self.literal(
            &Literal::Int {
                magnitude: 0,
                negative: false,
            },
            &argument.ty,
            span,
        );
        let checked = js.typed_arrow_expr(
            &[],
            vec![JsParam {
                name: parameter.to_string(),
                ty: Some(self.compile_type(&argument.ty)),
                optional: false,
            }],
            Some(self.compile_type(output)),
            js.conditional(
                js.binary(held(), BinaryOperator::StrictEquality, zero),
                when_zero,
                when_held,
            ),
        );
        js.call(checked, [value])
    }
}
