//! Binary operators.

use oxc_ast::ast::{BinaryOperator, Expression as JsExpression, LogicalOperator};

use super::super::super::TsCodegen;
use super::super::super::runtime::integer::IntMethod;
use super::super::super::runtime::javascript::{JavaScriptGlobal, MathMethod};
use super::super::super::runtime::ordering::{OrderingMember, TraitMethod};
use super::unchecked::is_inline;
use crate::ir::call::Proof;
use crate::ir::operator::{BinaryOp, Overflow};
use crate::ir::std_item::StdType;
use crate::ir::symbol::SpanId;
use crate::ir::types::{FloatType, Type};
use crate::translation::{Equality, Single};

impl<'a> TsCodegen<'_, 'a> {
    pub fn binary(
        &self,
        op: BinaryOp,
        left: JsExpression<'a>,
        right: JsExpression<'a>,
        operand_ty: &Type,
        proof: Option<&Proof>,
        span: SpanId,
    ) -> JsExpression<'a> {
        let js = &self.js;
        // An integer's own operator under `number-unchecked` is JavaScript's, whatever trait
        // proves it.
        let proof = proof.filter(|_| {
            !(self.decided().overflow == Overflow::Unchecked && matches!(operand_ty, Type::Int(_)))
        });
        if let Some(proof) = proof {
            let Some(dictionary) = self.trait_record(proof, span) else {
                return self.rejected(span, "rydshift: the operator proof is unavailable");
            };
            // An operator a trait overloads is the one method of that trait's record.
            if let Some(method) = TraitMethod::of_binary(op) {
                return js.call(js.member(dictionary, method.as_str()), [left, right]);
            }
            return match op {
                BinaryOp::Eq if self.decided().equality == Equality::Reference => {
                    js.binary(left, BinaryOperator::StrictEquality, right)
                }
                BinaryOp::Ne if self.decided().equality == Equality::Reference => {
                    js.binary(left, BinaryOperator::StrictInequality, right)
                }
                BinaryOp::Eq | BinaryOp::Ne => {
                    let equal = js.call(
                        js.member(dictionary, TraitMethod::Eq.as_str()),
                        [left, right],
                    );
                    if op == BinaryOp::Ne {
                        js.not(equal)
                    } else {
                        equal
                    }
                }
                BinaryOp::Lt | BinaryOp::Le | BinaryOp::Gt | BinaryOp::Ge => {
                    let ordering = js.call(
                        js.member(dictionary, TraitMethod::PartialCmp.as_str()),
                        [left, right],
                    );
                    let ordering = self.spill(
                        "ordering",
                        ordering,
                        &Type::Std(
                            StdType::Option,
                            vec![Type::Std(StdType::Ordering, Vec::new())],
                        ),
                    );
                    let relation = match op {
                        BinaryOp::Lt => vec![OrderingMember::Less],
                        BinaryOp::Le => vec![OrderingMember::Less, OrderingMember::Equal],
                        BinaryOp::Gt => vec![OrderingMember::Greater],
                        BinaryOp::Ge => vec![OrderingMember::Greater, OrderingMember::Equal],
                        BinaryOp::Add
                        | BinaryOp::Sub
                        | BinaryOp::Mul
                        | BinaryOp::Div
                        | BinaryOp::Rem
                        | BinaryOp::BitAnd
                        | BinaryOp::BitOr
                        | BinaryOp::BitXor
                        | BinaryOp::Shl
                        | BinaryOp::Shr
                        | BinaryOp::Eq
                        | BinaryOp::Ne => {
                            self.error(span, "rydshift: non-ordering operation in comparison");
                            Vec::new()
                        }
                    };
                    relation.into_iter().fold(js.bool(false), |result, value| {
                        js.logical(
                            result,
                            LogicalOperator::Or,
                            js.binary(
                                js.ident(&ordering),
                                BinaryOperator::StrictEquality,
                                js.string(value.as_str()),
                            ),
                        )
                    })
                }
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
                    self.rejected(span, "rydshift: an operator trait without its method")
                }
            };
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
            (None, Type::Bool) => match op {
                BinaryOp::BitAnd => {
                    js.not(js.not(js.binary(left, BinaryOperator::BitwiseAnd, right)))
                }
                BinaryOp::BitOr => {
                    js.not(js.not(js.binary(left, BinaryOperator::BitwiseOR, right)))
                }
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
            (None, Type::Int(int))
                if self.decided().overflow == Overflow::Unchecked && is_inline(op, *int) =>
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
            (None, Type::Int(int)) => match IntMethod::of_operator(op, self.decided().overflow) {
                Some(method) => js.call(self.int_method(*int, method), [left, right]),
                None => self.rejected(span, "rydshift: integer operator is not generated"),
            },
            (None, _) => self.rejected(span, "rydshift: arithmetic on this type is not generated"),
        }
    }
}
