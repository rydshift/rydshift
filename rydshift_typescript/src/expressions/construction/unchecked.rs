//! Integer operators under `integers = "unchecked"`: JavaScript's own, which give what Rust's
//! give wherever nothing overflows, on a number or a bigint as the program holds the type.

use oxc_ast::ast::{BinaryOperator, Expression as JsExpression};
use rydshift_ir::operator::BinaryOp;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::{IntType, Type};

use super::super::super::TsCodegen;
use super::super::super::runtime::RuntimeValue;
use super::super::super::runtime::crossing::CrossingMethod;
use super::super::super::runtime::integer::IntMethod;
use super::super::super::runtime::javascript::{JavaScriptGlobal, MathMethod};
use crate::decisions::IntegerHolding;

/// How an operator of an integer type is written inline.
enum Inline {
    /// The operator as it is.
    Plain(BinaryOperator),
    /// A division, its quotient truncated as an integer's is.
    Truncated,
    /// The operator, its result read as unsigned: a `u32`'s bits past 31 are a JavaScript bit
    /// operator's sign.
    Unsigned(BinaryOperator),
}

/// Whether a program that holds its integers as `holding` holds `int` as a bigint.
const fn held_as_bigint(int: IntType, holding: IntegerHolding) -> bool {
    match int {
        IntType::I64 | IntType::U64 | IntType::I128 | IntType::U128 => {
            !matches!(holding, IntegerHolding::Number)
        }
        IntType::Isize | IntType::Usize => matches!(holding, IntegerHolding::Bigint),
        IntType::I8 | IntType::I16 | IntType::I32 | IntType::U8 | IntType::U16 | IntType::U32 => {
            false
        }
    }
}

/// How `op` of `int` is written inline, held as `holding` holds it, or none where JavaScript's
/// operator does not give what Rust's does for every value in range: a bit operator and a shift
/// of a number wider than 32 bits, which JavaScript reads as 32 bits, and of a bigint, whose
/// bits are never dropped.
fn inline(op: BinaryOp, int: IntType, holding: IntegerHolding) -> Option<Inline> {
    if matches!(holding, IntegerHolding::Exact) && matches!(int, IntType::Isize | IntType::Usize) {
        return None;
    }
    if held_as_bigint(int, holding) {
        return match op {
            BinaryOp::Add => Some(Inline::Plain(BinaryOperator::Addition)),
            BinaryOp::Sub => Some(Inline::Plain(BinaryOperator::Subtraction)),
            BinaryOp::Mul => Some(Inline::Plain(BinaryOperator::Multiplication)),
            BinaryOp::Rem => Some(Inline::Plain(BinaryOperator::Remainder)),
            // A bigint's quotient is truncated as an integer's is.
            BinaryOp::Div => Some(Inline::Plain(BinaryOperator::Division)),
            BinaryOp::BitAnd
            | BinaryOp::BitOr
            | BinaryOp::BitXor
            | BinaryOp::Shl
            | BinaryOp::Shr
            | BinaryOp::Eq
            | BinaryOp::Ne
            | BinaryOp::Lt
            | BinaryOp::Le
            | BinaryOp::Gt
            | BinaryOp::Ge => None,
        };
    }
    let (narrow, signed, unsigned_32) = match int {
        IntType::I8 | IntType::I16 | IntType::I32 => (true, true, false),
        IntType::U8 | IntType::U16 => (true, false, false),
        IntType::U32 => (true, false, true),
        IntType::I64
        | IntType::I128
        | IntType::Isize
        | IntType::U64
        | IntType::U128
        | IntType::Usize => (false, false, false),
    };
    let bitwise = |operator: BinaryOperator| {
        if unsigned_32 {
            Inline::Unsigned(operator)
        } else {
            Inline::Plain(operator)
        }
    };
    Some(match op {
        BinaryOp::Add => Inline::Plain(BinaryOperator::Addition),
        BinaryOp::Sub => Inline::Plain(BinaryOperator::Subtraction),
        BinaryOp::Mul => Inline::Plain(BinaryOperator::Multiplication),
        BinaryOp::Rem => Inline::Plain(BinaryOperator::Remainder),
        BinaryOp::Div => Inline::Truncated,
        BinaryOp::BitAnd | BinaryOp::BitOr | BinaryOp::BitXor | BinaryOp::Shl | BinaryOp::Shr
            if !narrow =>
        {
            return None;
        }
        BinaryOp::BitAnd => bitwise(BinaryOperator::BitwiseAnd),
        BinaryOp::BitOr => bitwise(BinaryOperator::BitwiseOR),
        BinaryOp::BitXor => bitwise(BinaryOperator::BitwiseXOR),
        BinaryOp::Shl => bitwise(BinaryOperator::ShiftLeft),
        BinaryOp::Shr if signed => Inline::Plain(BinaryOperator::ShiftRight),
        BinaryOp::Shr => Inline::Plain(BinaryOperator::ShiftRightZeroFill),
        BinaryOp::Eq | BinaryOp::Ne | BinaryOp::Lt | BinaryOp::Le | BinaryOp::Gt | BinaryOp::Ge => {
            return None;
        }
    })
}

/// How a value of `int` is handed to the runtime as the bigint it holds it as: a width of 64 or
/// 128 bits; none for another, which it holds as the program does.
fn into_bigint(int: IntType) -> Option<CrossingMethod> {
    match int {
        IntType::U64 => Some(CrossingMethod::BigU64),
        IntType::I64 => Some(CrossingMethod::BigI64),
        IntType::U128 => Some(CrossingMethod::BigU128),
        IntType::I128 => Some(CrossingMethod::BigI128),
        IntType::I8
        | IntType::I16
        | IntType::I32
        | IntType::Isize
        | IntType::U8
        | IntType::U16
        | IntType::U32
        | IntType::Usize => None,
    }
}

/// Whether `op` of `int`, held as `holding` holds it, is written inline under `unchecked`.
pub(super) fn is_inline(op: BinaryOp, int: IntType, holding: IntegerHolding) -> bool {
    inline(op, int, holding).is_some()
}

/// Whether `op` is a non-panicking bitwise operation (`&`, `|`, `^`) on a 8/16/32-bit JS number.
pub(super) const fn is_inline_bitwise(op: BinaryOp, int: IntType) -> bool {
    matches!(op, BinaryOp::BitAnd | BinaryOp::BitOr | BinaryOp::BitXor)
        && matches!(
            int,
            IntType::I8 | IntType::I16 | IntType::I32 | IntType::U8 | IntType::U16 | IntType::U32
        )
}

/// Whether `rhs_ty` is guaranteed to be held as a JS `number` (never `bigint` or hybrid).
const fn rhs_is_js_number(rhs_ty: Option<&Type>, holding: IntegerHolding) -> bool {
    let Some(Type::Int(rhs_int)) = rhs_ty else {
        return false;
    };
    if matches!(holding, IntegerHolding::Exact)
        && matches!(rhs_int, IntType::Isize | IntType::Usize)
    {
        return false;
    }
    !held_as_bigint(*rhs_int, holding)
}

/// Whether `op` of `int` can be written inline with exact wrapping semantics on JS `number`s.
pub(super) const fn is_inline_wrapping(
    op: BinaryOp,
    int: IntType,
    rhs_ty: Option<&Type>,
    holding: IntegerHolding,
) -> bool {
    if !matches!(
        int,
        IntType::I8 | IntType::I16 | IntType::I32 | IntType::U8 | IntType::U16 | IntType::U32
    ) {
        return false;
    }
    match op {
        BinaryOp::Add | BinaryOp::Sub | BinaryOp::Mul => true,
        BinaryOp::Shl | BinaryOp::Shr => rhs_is_js_number(rhs_ty, holding),
        _ => false,
    }
}

impl<'a> TsCodegen<'_, 'a> {
    /// `method` of `int` under `unchecked`, where `int` is 64 or 128 bits the program holds as a
    /// number: computed by the runtime on the bigints it holds them as, its first `widened`
    /// operands handed over as such, and rounded back, as anything past 2^53 is. None for
    /// another width, or one the program holds as the runtime does.
    pub(crate) fn rounded_wide(
        &self,
        int: IntType,
        method: IntMethod,
        operands: Vec<JsExpression<'a>>,
        widened: usize,
    ) -> Result<JsExpression<'a>, Vec<JsExpression<'a>>> {
        let Some(into) = into_bigint(int).filter(|_| self.program.integers.crosses(int)) else {
            return Err(operands);
        };
        let js = &self.js;
        let crossing = |method: CrossingMethod| {
            self.runtime_member(RuntimeValue::IntegerCrossing, method.as_str())
        };
        let handed: Vec<JsExpression<'a>> = operands
            .into_iter()
            .enumerate()
            .map(|(position, operand)| {
                if position < widened {
                    js.call(crossing(into), [operand])
                } else {
                    operand
                }
            })
            .collect();
        let computed = js.call(
            self.runtime_member(
                RuntimeValue::of_int(int, IntegerHolding::Exact),
                method.as_str(),
            ),
            handed,
        );
        Ok(js.call(crossing(CrossingMethod::Rounded), [computed]))
    }

    /// `left op right` of `int`, written inline, which `is_inline` says it is.
    pub(super) fn unchecked_binary(
        &self,
        op: BinaryOp,
        int: IntType,
        left: JsExpression<'a>,
        right: JsExpression<'a>,
        span: SpanId,
    ) -> JsExpression<'a> {
        let js = &self.js;
        let Some(inline) = inline(op, int, self.program.integers) else {
            return self.rejected(
                span,
                "rydshift: an integer operator written inline that is not",
            );
        };
        match inline {
            Inline::Plain(operator) => js.binary(left, operator, right),
            Inline::Truncated => js.call(
                js.member(
                    js.ident(JavaScriptGlobal::Math.as_str()),
                    MathMethod::Trunc.as_str(),
                ),
                [js.binary(left, BinaryOperator::Division, right)],
            ),
            Inline::Unsigned(operator) => js.binary(
                js.binary(left, operator, right),
                BinaryOperator::ShiftRightZeroFill,
                js.number(0.0),
            ),
        }
    }

    /// Non-panicking bitwise `&`, `|`, `^` on 8/16/32-bit integers under any overflow mode.
    pub(super) fn bitwise_binary(
        &self,
        op: BinaryOp,
        int: IntType,
        left: JsExpression<'a>,
        right: JsExpression<'a>,
        span: SpanId,
    ) -> JsExpression<'a> {
        let js = &self.js;
        let operator = match op {
            BinaryOp::BitAnd => BinaryOperator::BitwiseAnd,
            BinaryOp::BitOr => BinaryOperator::BitwiseOR,
            BinaryOp::BitXor => BinaryOperator::BitwiseXOR,
            _ => {
                return self.rejected(
                    span,
                    "rydshift: an integer operator written inline that is not",
                );
            }
        };
        let raw = js.binary(left, operator, right);
        if int == IntType::U32 {
            js.binary(raw, BinaryOperator::ShiftRightZeroFill, js.number(0.0))
        } else {
            raw
        }
    }

    /// Wrapping `+`, `-`, `*`, `<<`, `>>` on 8/16/32-bit integers with exact Rust wraparound.
    pub(super) fn wrapping_binary(
        &self,
        op: BinaryOp,
        int: IntType,
        left: JsExpression<'a>,
        right: JsExpression<'a>,
        span: SpanId,
    ) -> JsExpression<'a> {
        let js = &self.js;
        match op {
            BinaryOp::Add => {
                self.wrap_narrow(int, js.binary(left, BinaryOperator::Addition, right))
            }
            BinaryOp::Sub => {
                self.wrap_narrow(int, js.binary(left, BinaryOperator::Subtraction, right))
            }
            BinaryOp::Mul => match int {
                IntType::I32 => js.call(
                    js.member(
                        js.ident(JavaScriptGlobal::Math.as_str()),
                        MathMethod::Imul.as_str(),
                    ),
                    [left, right],
                ),
                IntType::U32 => {
                    let product = js.call(
                        js.member(
                            js.ident(JavaScriptGlobal::Math.as_str()),
                            MathMethod::Imul.as_str(),
                        ),
                        [left, right],
                    );
                    js.binary(product, BinaryOperator::ShiftRightZeroFill, js.number(0.0))
                }
                _ => self.wrap_narrow(int, js.binary(left, BinaryOperator::Multiplication, right)),
            },
            BinaryOp::Shl => match int {
                IntType::I32 => js.binary(left, BinaryOperator::ShiftLeft, right),
                IntType::U32 => js.binary(
                    js.binary(left, BinaryOperator::ShiftLeft, right),
                    BinaryOperator::ShiftRightZeroFill,
                    js.number(0.0),
                ),
                IntType::I8 | IntType::U8 => {
                    let shift = js.binary(right, BinaryOperator::BitwiseAnd, js.number(7.0));
                    self.wrap_narrow(int, js.binary(left, BinaryOperator::ShiftLeft, shift))
                }
                IntType::I16 | IntType::U16 => {
                    let shift = js.binary(right, BinaryOperator::BitwiseAnd, js.number(15.0));
                    self.wrap_narrow(int, js.binary(left, BinaryOperator::ShiftLeft, shift))
                }
                _ => self.rejected(
                    span,
                    "rydshift: an integer operator written inline that is not",
                ),
            },
            BinaryOp::Shr => match int {
                IntType::I32 => js.binary(left, BinaryOperator::ShiftRight, right),
                IntType::U32 => js.binary(left, BinaryOperator::ShiftRightZeroFill, right),
                IntType::I8 => {
                    let shift = js.binary(right, BinaryOperator::BitwiseAnd, js.number(7.0));
                    js.binary(left, BinaryOperator::ShiftRight, shift)
                }
                IntType::U8 => {
                    let shift = js.binary(right, BinaryOperator::BitwiseAnd, js.number(7.0));
                    js.binary(left, BinaryOperator::ShiftRightZeroFill, shift)
                }
                IntType::I16 => {
                    let shift = js.binary(right, BinaryOperator::BitwiseAnd, js.number(15.0));
                    js.binary(left, BinaryOperator::ShiftRight, shift)
                }
                IntType::U16 => {
                    let shift = js.binary(right, BinaryOperator::BitwiseAnd, js.number(15.0));
                    js.binary(left, BinaryOperator::ShiftRightZeroFill, shift)
                }
                _ => self.rejected(
                    span,
                    "rydshift: an integer operator written inline that is not",
                ),
            },
            _ => self.rejected(
                span,
                "rydshift: an integer operator written inline that is not",
            ),
        }
    }

    /// Truncates/sign-extends an exact integer value to `int`'s wrapping range.
    pub(super) fn wrap_narrow(&self, int: IntType, value: JsExpression<'a>) -> JsExpression<'a> {
        let js = &self.js;
        match int {
            IntType::I32 => js.binary(value, BinaryOperator::BitwiseOR, js.number(0.0)),
            IntType::U32 => js.binary(value, BinaryOperator::ShiftRightZeroFill, js.number(0.0)),
            IntType::I8 => js.binary(
                js.binary(value, BinaryOperator::ShiftLeft, js.number(24.0)),
                BinaryOperator::ShiftRight,
                js.number(24.0),
            ),
            IntType::U8 => js.binary(value, BinaryOperator::BitwiseAnd, js.number(255.0)),
            IntType::I16 => js.binary(
                js.binary(value, BinaryOperator::ShiftLeft, js.number(16.0)),
                BinaryOperator::ShiftRight,
                js.number(16.0),
            ),
            IntType::U16 => js.binary(value, BinaryOperator::BitwiseAnd, js.number(65535.0)),
            _ => value,
        }
    }
}
