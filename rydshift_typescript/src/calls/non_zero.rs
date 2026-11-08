//! `num::NonZero`'s own functions. A `NonZero` is the integer it holds, as the program holds the
//! integer, so `get` gives the value as it is, and so does what the standard library makes of an
//! integer it proves is not zero; `new` and `TryFrom` give it where it is not zero and what Rust's
//! give of a zero otherwise: `None`, and `TryFromIntError(Zero)`. Its conversions are the
//! integers', and its parses the integer's, which refuse a zero.

use oxc_ast::ast::{BinaryOperator, Expression as JsExpression, TSType};
use rydshift_ir::expression::{Expression, Literal};
use rydshift_ir::std_item::StdType;
use rydshift_ir::std_item::non_zero::{NonZeroFunction, held_integer, integer_of};
use rydshift_ir::std_item::num::{NumMethod, Numeric};
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::{IntType, Type};

use super::super::TsCodegen;
use super::super::js::Param as JsParam;
use super::super::runtime::RuntimeValue;
use super::super::runtime::integer::IntMethod;
use super::super::runtime::methods::member_case;
use super::super::runtime::ordering::TraitRecordMember;
use super::super::types::is_bigint;
use crate::decisions::IntegerHolding;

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

/// What the runtime's `ParseIntError` namespace makes a record with.
#[derive(Clone, Copy)]
enum ParseIntErrorMember {
    /// The `FromStr` of a `NonZero`, of its integer's.
    RefusingZero,
    /// A `NonZero`'s parse of what its integer's parse gave.
    ZeroRefused,
}

impl ParseIntErrorMember {
    const fn as_str(self) -> &'static str {
        match self {
            Self::RefusingZero => "refusingZero",
            Self::ZeroRefused => "zeroRefused",
        }
    }
}

/// A function of `NonZero` that checks the integer it is handed for a zero.
#[derive(Clone, Copy)]
enum Checked {
    /// `new`, which gives `None` of a zero.
    New,
    /// `TryFrom`, which gives `TryFromIntError(Zero)` of one.
    TryFrom,
}

impl<'a> TsCodegen<'_, 'a> {
    /// `function` of the integer `arguments` holds, giving `output`.
    pub(crate) fn non_zero_call(
        &self,
        function: NonZeroFunction,
        arguments: &[&Expression],
        output: &Type,
        span: SpanId,
        mut values: impl Iterator<Item = JsExpression<'a>>,
    ) -> JsExpression<'a> {
        let (Some(value), Some(argument)) = (values.next(), arguments.first()) else {
            return self.rejected(
                span,
                "rydshift: a function of `NonZero` without its integer",
            );
        };
        match function {
            // The integer itself, which cannot panic, so its location goes to nothing.
            NonZeroFunction::Get | NonZeroFunction::Proven => {
                self.caller_consumed.set(true);
                value
            }
            NonZeroFunction::New => {
                self.checked_non_zero(Checked::New, value, &argument.ty, output, span)
            }
            NonZeroFunction::TryFrom => {
                self.checked_non_zero(Checked::TryFrom, value, &argument.ty, output, span)
            }
            NonZeroFunction::Midpoint(int) => match values.next() {
                Some(rhs) => self.non_zero_midpoint(int, value, rhs),
                None => self.rejected(
                    span,
                    "rydshift: a function of `NonZero` without its integer",
                ),
            },
            NonZeroFunction::DivCeil(int) => match values.next() {
                Some(rhs) => self.non_zero_div_ceil(int, value, rhs),
                None => self.rejected(
                    span,
                    "rydshift: a function of `NonZero` without its integer",
                ),
            },
            // The integer's logarithm, of a value that is never zero.
            NonZeroFunction::Ilog2(int) => self.js.call(
                self.numeric_member(Numeric::Int(int), NumMethod::Ilog2, span),
                [value],
            ),
            NonZeroFunction::Ilog10(int) => self.js.call(
                self.numeric_member(Numeric::Int(int), NumMethod::Ilog10, span),
                [value],
            ),
            // The integers' division, whose divisor is never zero.
            NonZeroFunction::Quotient(int) => match values.next() {
                Some(rhs) => self
                    .js
                    .call(self.held_method(int, IntMethod::Div), [value, rhs]),
                None => self.rejected(
                    span,
                    "rydshift: a function of `NonZero` without its integer",
                ),
            },
            NonZeroFunction::Remainder(int) => match values.next() {
                Some(rhs) => self
                    .js
                    .call(self.held_method(int, IntMethod::Rem), [value, rhs]),
                None => self.rejected(
                    span,
                    "rydshift: a function of `NonZero` without its integer",
                ),
            },
            // The integer's parse, whose radix check panics as Rust's does, then a zero refused.
            NonZeroFunction::FromStrRadix(int) => self.js.call(
                self.runtime_member(
                    RuntimeValue::ParseIntError,
                    ParseIntErrorMember::ZeroRefused.as_str(),
                ),
                [self.js.call(
                    self.runtime_member(
                        RuntimeValue::of_int(int, IntegerHolding::Exact),
                        &member_case(NumMethod::FromStrRadix.name()),
                    ),
                    std::iter::once(value).chain(values),
                )],
            ),
        }
    }

    /// `value`, of the type `integer`, where it is not zero, and what `checked` gives of a zero
    /// where it is. The value is read once, as the parameter of a function called where the call
    /// is, so it is evaluated where Rust evaluates it.
    fn checked_non_zero(
        &self,
        checked: Checked,
        value: JsExpression<'a>,
        integer: &Type,
        output: &Type,
        span: SpanId,
    ) -> JsExpression<'a> {
        let js = &self.js;
        let parameter = "value";
        let held = || js.ident(parameter);
        let (when_held, when_zero) = match checked {
            Checked::New => (held(), js.null()),
            Checked::TryFrom => (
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
            integer,
            span,
        );
        let checking = js.typed_arrow_expr(
            &[],
            vec![JsParam {
                name: parameter.to_string(),
                ty: Some(self.compile_type(integer)),
                optional: false,
            }],
            Some(self.compile_type(output)),
            js.conditional(
                js.binary(held(), BinaryOperator::StrictEquality, zero),
                when_zero,
                when_held,
            ),
        );
        js.call(checking, [value])
    }

    /// The runtime's member `method` of `int`, which a call of a function of `NonZero` the runtime
    /// has no counterpart of is handed its integers as: the crossing of the call's own integers
    /// made them as the runtime holds them.
    fn held_method(&self, int: IntType, method: IntMethod) -> JsExpression<'a> {
        self.runtime_member(
            RuntimeValue::of_int(int, IntegerHolding::Exact),
            method.as_str(),
        )
    }

    /// The type of a value of `int` as the runtime holds it.
    fn held_type(&self, int: IntType) -> TSType<'a> {
        if is_bigint(int, IntegerHolding::Exact) {
            self.js.ty_bigint()
        } else {
            self.js.ty_number()
        }
    }

    /// `NonZero::midpoint`, as the standard library's `((lhs ^ rhs) >> 1) + (lhs & rhs)`, which
    /// never overflows. Each operand is read twice, so both are parameters of a function called
    /// where the call is.
    fn non_zero_midpoint(
        &self,
        int: IntType,
        lhs: JsExpression<'a>,
        rhs: JsExpression<'a>,
    ) -> JsExpression<'a> {
        let js = &self.js;
        let (left, right) = ("left", "right");
        let parameter = |name: &str| JsParam {
            name: name.to_string(),
            ty: Some(self.held_type(int)),
            optional: false,
        };
        let halved = js.call(
            self.held_method(int, IntMethod::Shr),
            [
                js.call(
                    self.held_method(int, IntMethod::BitXor),
                    [js.ident(left), js.ident(right)],
                ),
                js.number(1.0),
            ],
        );
        let common = js.call(
            self.held_method(int, IntMethod::BitAnd),
            [js.ident(left), js.ident(right)],
        );
        let midpoint = js.typed_arrow_expr(
            &[],
            vec![parameter(left), parameter(right)],
            Some(self.held_type(int)),
            js.call(
                self.held_method(int, IntMethod::WrappingAdd),
                [halved, common],
            ),
        );
        js.call(midpoint, [lhs, rhs])
    }

    /// `NonZero::div_ceil`, as the standard library's `(lhs - 1) / rhs + 1`: neither is zero, so
    /// no step overflows.
    fn non_zero_div_ceil(
        &self,
        int: IntType,
        lhs: JsExpression<'a>,
        rhs: JsExpression<'a>,
    ) -> JsExpression<'a> {
        let js = &self.js;
        let one = || {
            if is_bigint(int, IntegerHolding::Exact) {
                js.bigint("1")
            } else {
                js.number(1.0)
            }
        };
        let quotient = js.call(
            self.held_method(int, IntMethod::Div),
            [
                js.call(self.held_method(int, IntMethod::WrappingSub), [lhs, one()]),
                rhs,
            ],
        );
        js.call(
            self.held_method(int, IntMethod::WrappingAdd),
            [quotient, one()],
        )
    }

    /// The record of `FromStr` of `ty`, a `NonZero`: its integer's, which refuses a zero.
    pub(crate) fn non_zero_from_str_record(&self, ty: &Type) -> Option<JsExpression<'a>> {
        let Type::Int(int) = held_integer(ty.peel_references())? else {
            return None;
        };
        let integer = self.runtime_member(
            RuntimeValue::of_int(*int, self.program.integers),
            TraitRecordMember::FromStr.as_str(),
        );
        Some(self.js.call(
            self.runtime_member(
                RuntimeValue::ParseIntError,
                ParseIntErrorMember::RefusingZero.as_str(),
            ),
            [integer],
        ))
    }

    /// `value`, of `from`, as `to` by the standard library's `From`, where either is a `NonZero`:
    /// the integers' conversion, as each is held as its integer. `value` back where neither is.
    pub(crate) fn non_zero_converted(
        &self,
        value: JsExpression<'a>,
        from: &Type,
        to: &Type,
        span: SpanId,
    ) -> Result<JsExpression<'a>, JsExpression<'a>> {
        let (source, target) = (from.peel_references(), to.peel_references());
        if held_integer(source).is_none() && held_integer(target).is_none() {
            return Err(value);
        }
        Ok(self.converted(
            value,
            integer_of(source),
            integer_of(target),
            &[],
            None,
            span,
        ))
    }

    /// `value`, of `from`, as `to` by the standard library's `TryFrom`, where `to` is a
    /// `NonZero`: of its integer, the value where it is not zero; of a `NonZero` of another, as
    /// the integers convert, since a value that converts is the same value. `value` back where
    /// `to` is none.
    pub(crate) fn non_zero_try_cast(
        &self,
        value: JsExpression<'a>,
        from: &Type,
        to: &Type,
        span: SpanId,
    ) -> Result<JsExpression<'a>, JsExpression<'a>> {
        let source = from.peel_references();
        let Some(held) = held_integer(to) else {
            return Err(value);
        };
        if source == held {
            let output = Type::Std(
                StdType::Result,
                vec![to.clone(), Type::Std(StdType::TryFromIntError, Vec::new())],
            );
            return Ok(self.checked_non_zero(Checked::TryFrom, value, held, &output, span));
        }
        match held_integer(source) {
            Some(source) => Ok(self.try_cast(value, source, held, span)),
            None => Err(value),
        }
    }
}
