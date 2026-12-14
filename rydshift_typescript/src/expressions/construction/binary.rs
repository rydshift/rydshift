//! Binary operators.

use oxc_ast::ast::{BinaryOperator, Expression as JsExpression, UnaryOperator};
use rydshift_ir::call::{Proof, ProofSource};
use rydshift_ir::operator::{BinaryOp, Overflow};
use rydshift_ir::std_item::StdType;
use rydshift_ir::symbol::{CallerLocation, SpanId};
use rydshift_ir::types::{FloatType, Type};

use super::super::super::TsCodegen;
use super::super::super::runtime::RuntimeValue;
use super::super::super::runtime::integer::IntMethod;
use super::super::super::runtime::javascript::{JavaScriptGlobal, MathMethod};
use super::super::super::runtime::ordering::CmpRelation;
use super::super::super::runtime::trait_records::TraitMethod;
use super::unchecked::{is_inline, is_inline_bitwise, is_inline_wrapping};
use crate::decisions::Single;

/// How an operator is dispatched: the proof of the trait that overloads it, where one does, and
/// the location it hands what may panic.
#[derive(Clone, Copy, Default)]
pub(crate) struct OperatorDispatch<'p> {
    pub proof: Option<&'p Proof>,
    pub caller: Option<CallerLocation>,
    pub rhs_ty: Option<&'p Type>,
}

impl<'a> TsCodegen<'_, 'a> {
    pub(crate) fn binary(
        &self,
        op: BinaryOp,
        left: JsExpression<'a>,
        right: JsExpression<'a>,
        operand_ty: &Type,
        dispatch: OperatorDispatch<'_>,
        span: SpanId,
    ) -> JsExpression<'a> {
        let OperatorDispatch {
            proof,
            caller,
            rhs_ty,
        } = dispatch;
        let js = &self.js;
        // A `NonZero` is the integer it holds, whose operators its own are.
        let operand_ty = match operand_ty {
            Type::Std(StdType::NonZero, held)
                if let Some(integer @ Type::Int(_)) = held.first() =>
            {
                integer
            }
            other => other,
        };
        // A builtin operator on a primitive calls no trait method, so it is the operator itself
        // (an integer's checked through the runtime's method) whatever impl proves it.
        let proof = proof.filter(|proof| {
            matches!(proof.source, ProofSource::Local(_))
                || !matches!(operand_ty, Type::Bool | Type::Int(_) | Type::Float(_))
        });
        if matches!(operand_ty, Type::Function { .. })
            && let Some(operator) = address_comparison(op)
        {
            let address = |value| {
                js.call(
                    self.runtime_member(RuntimeValue::Mem, "functionAddress"),
                    [value],
                )
            };
            return js.binary(address(left), operator, address(right));
        }
        if let Some(proof) = proof {
            let Some(dictionary) = self.trait_record(proof, span) else {
                return self.rejected(span, "rydshift: the operator proof is unavailable");
            };
            let location = self.handed_caller(self.record_caller(proof, caller, None), span);
            // An operator a trait overloads is the one method of that trait's record.
            if let Some(method) = TraitMethod::of_binary(op) {
                return js.call(
                    js.member(dictionary, method.as_str()),
                    [left, right].into_iter().chain(location),
                );
            }
            // A comparison is the type's own method where it has one, and otherwise the
            // library's default over `eq` or `partial_cmp`, as Rust calls them.
            let relation = match op {
                BinaryOp::Eq => {
                    return js.call(
                        js.member(dictionary, TraitMethod::Eq.as_str()),
                        [left, right].into_iter().chain(location),
                    );
                }
                BinaryOp::Ne => CmpRelation::Ne,
                BinaryOp::Lt => CmpRelation::Lt,
                BinaryOp::Le => CmpRelation::Le,
                BinaryOp::Gt => CmpRelation::Gt,
                BinaryOp::Ge => CmpRelation::Ge,
                BinaryOp::Add
                | BinaryOp::Sub
                | BinaryOp::Mul
                | BinaryOp::Div
                | BinaryOp::Rem
                | BinaryOp::BitAnd
                | BinaryOp::BitOr
                | BinaryOp::BitXor
                | BinaryOp::Shl
                | BinaryOp::Shr => {
                    return self.rejected(span, "rydshift: an operator trait without its method");
                }
            };
            return js.call(
                self.runtime_member(RuntimeValue::Cmp, relation.as_str()),
                [dictionary, left, right].into_iter().chain(location),
            );
        }
        let comparison = match op {
            BinaryOp::Eq => Some(BinaryOperator::StrictEquality),
            BinaryOp::Ne => Some(BinaryOperator::StrictInequality),
            BinaryOp::Lt => Some(BinaryOperator::LessThan),
            BinaryOp::Le => Some(BinaryOperator::LessEqualThan),
            BinaryOp::Gt => Some(BinaryOperator::GreaterThan),
            BinaryOp::Ge => Some(BinaryOperator::GreaterEqualThan),
            BinaryOp::Add
            | BinaryOp::Sub
            | BinaryOp::Mul
            | BinaryOp::Div
            | BinaryOp::Rem
            | BinaryOp::BitAnd
            | BinaryOp::BitOr
            | BinaryOp::BitXor
            | BinaryOp::Shl
            | BinaryOp::Shr => None,
        };
        match (comparison, operand_ty) {
            (Some(operator), Type::Bool | Type::Int(_) | Type::Float(_)) => {
                js.binary(left, operator, right)
            }
            (
                Some(
                    operator @ (BinaryOperator::StrictEquality | BinaryOperator::StrictInequality),
                ),
                Type::Char | Type::Str | Type::Std(StdType::String, _),
            ) => js.binary(left, operator, right),
            (Some(_), _) => self.rejected(span, "rydshift: this comparison is not generated"),
            // Both sides are evaluated, as numbers, which TypeScript takes `&` and `|` of.
            (None, Type::Bool) => match op {
                BinaryOp::BitAnd => js.not(js.not(js.binary(
                    js.unary(UnaryOperator::UnaryPlus, left),
                    BinaryOperator::BitwiseAnd,
                    js.unary(UnaryOperator::UnaryPlus, right),
                ))),
                BinaryOp::BitOr => js.not(js.not(js.binary(
                    js.unary(UnaryOperator::UnaryPlus, left),
                    BinaryOperator::BitwiseOR,
                    js.unary(UnaryOperator::UnaryPlus, right),
                ))),
                BinaryOp::BitXor => js.binary(left, BinaryOperator::StrictInequality, right),
                BinaryOp::Add
                | BinaryOp::Sub
                | BinaryOp::Mul
                | BinaryOp::Div
                | BinaryOp::Rem
                | BinaryOp::Shl
                | BinaryOp::Shr
                | BinaryOp::Eq
                | BinaryOp::Ne
                | BinaryOp::Lt
                | BinaryOp::Le
                | BinaryOp::Gt
                | BinaryOp::Ge => self.rejected(span, "rydshift: unsupported boolean operator"),
            },
            (None, Type::Float(float)) => {
                let operator = match op {
                    BinaryOp::Add => BinaryOperator::Addition,
                    BinaryOp::Sub => BinaryOperator::Subtraction,
                    BinaryOp::Mul => BinaryOperator::Multiplication,
                    BinaryOp::Div => BinaryOperator::Division,
                    BinaryOp::Rem => BinaryOperator::Remainder,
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
                    | BinaryOp::Ge => {
                        return self.rejected(span, "rydshift: unsupported float operator");
                    }
                };
                let result = js.binary(left, operator, right);
                match float {
                    FloatType::F32 if self.decided().single == Single::Double => result,
                    FloatType::F32 => js.call(
                        js.member(
                            js.ident(JavaScriptGlobal::Math.as_str()),
                            MathMethod::Fround.as_str(),
                        ),
                        [result],
                    ),
                    FloatType::F64 => result,
                }
            }
            (None, Type::Int(int)) if is_inline_bitwise(op, *int) => {
                self.bitwise_binary(op, *int, left, right, span)
            }
            (None, Type::Int(int))
                if self.decided().overflow == Overflow::Wrapping
                    && is_inline_wrapping(op, *int, rhs_ty, self.program.integers) =>
            {
                self.wrapping_binary(op, *int, left, right, span)
            }
            (None, Type::Int(int))
                if self.decided().overflow == Overflow::Unchecked
                    && is_inline(op, *int, self.program.integers) =>
            {
                self.unchecked_binary(op, *int, left, right, span)
            }
            // A shift's amount is of its own type, which crosses as it is.
            (None, Type::Int(int)) if self.decided().overflow == Overflow::Unchecked => {
                let Some(method) = IntMethod::of_operator(op, Overflow::Unchecked) else {
                    return self.rejected(span, "rydshift: integer operator is not generated");
                };
                let widened = if matches!(op, BinaryOp::Shl | BinaryOp::Shr) {
                    1
                } else {
                    2
                };
                match self.rounded_wide(*int, method, vec![left, right], widened) {
                    Ok(rounded) => rounded,
                    Err(operands) => js.call(self.int_method(*int, method), operands),
                }
            }
            // A checked operator panics where its expression is.
            (None, Type::Int(int)) => match IntMethod::of_operator(op, self.decided().overflow) {
                Some(method) => js.call(
                    self.int_method(*int, method),
                    [left, right]
                        .into_iter()
                        .chain(self.handed_caller(caller, span)),
                ),
                None => self.rejected(span, "rydshift: integer operator is not generated"),
            },
            (None, _) => self.rejected(span, "rydshift: arithmetic on this type is not generated"),
        }
    }
}

/// The operator that compares two addresses as `op` does, where it is a comparison.
const fn address_comparison(op: BinaryOp) -> Option<BinaryOperator> {
    match op {
        BinaryOp::Eq => Some(BinaryOperator::StrictEquality),
        BinaryOp::Ne => Some(BinaryOperator::StrictInequality),
        BinaryOp::Lt => Some(BinaryOperator::LessThan),
        BinaryOp::Le => Some(BinaryOperator::LessEqualThan),
        BinaryOp::Gt => Some(BinaryOperator::GreaterThan),
        BinaryOp::Ge => Some(BinaryOperator::GreaterEqualThan),
        BinaryOp::Add
        | BinaryOp::Sub
        | BinaryOp::Mul
        | BinaryOp::Div
        | BinaryOp::Rem
        | BinaryOp::BitAnd
        | BinaryOp::BitOr
        | BinaryOp::BitXor
        | BinaryOp::Shl
        | BinaryOp::Shr => None,
    }
}
