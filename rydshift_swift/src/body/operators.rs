//! Rust's operators on primitive values.

mod logical;

use rydshift_ir::call::{Proof, ProofSource};
use rydshift_ir::expression::Expression;
use rydshift_ir::operator::{BinaryOp, Overflow, UnaryOp};
use rydshift_ir::symbol::{CallerLocation, SpanId};
use rydshift_ir::types::{FloatType, IntType, Type};

use super::Lowering;
use crate::runtime::Runtime;
use crate::swift::{
    Argument, Expression as SwiftExpression, Literal, Statement, Type as SwiftType,
};
use crate::types;
use crate::types::mutable_reference_is_object;

/// A type whose operators Swift's own operators compute.
#[derive(Clone, Copy)]
enum Primitive {
    Int(IntType),
    Float(FloatType),
    Bool,
    Char,
    Unit,
}

impl Primitive {
    fn of(ty: &Type) -> Option<Primitive> {
        match ty {
            Type::Int(int) => Some(Primitive::Int(*int)),
            Type::Float(float) => Some(Primitive::Float(*float)),
            Type::Bool => Some(Primitive::Bool),
            Type::Char => Some(Primitive::Char),
            Type::Unit => Some(Primitive::Unit),
            Type::Reference { pointee, .. } => Primitive::of(pointee),
            Type::Never
            | Type::Str
            | Type::Parameter(_)
            | Type::Projection { .. }
            | Type::Tuple(_)
            | Type::Array { .. }
            | Type::Slice(_)
            | Type::Function { .. }
            | Type::TraitObject(_)
            | Type::Adt(..)
            | Type::Std(..)
            | Type::RawPointer { .. }
            | Type::Host(_) => None,
        }
    }
}

/// An operator that computes a value from two of one type.
#[derive(Clone, Copy)]
pub(super) enum Arithmetic {
    Add,
    Sub,
    Mul,
    Div,
    Rem,
    BitAnd,
    BitOr,
    BitXor,
    Shl,
    Shr,
}

/// A binary operator: a comparison, as Swift writes it, or arithmetic.
enum Operator {
    Compare(&'static str),
    Arithmetic(Arithmetic),
}

impl Operator {
    fn of(op: BinaryOp) -> Operator {
        match op {
            BinaryOp::Eq => Operator::Compare("=="),
            BinaryOp::Ne => Operator::Compare("!="),
            BinaryOp::Lt => Operator::Compare("<"),
            BinaryOp::Le => Operator::Compare("<="),
            BinaryOp::Gt => Operator::Compare(">"),
            BinaryOp::Ge => Operator::Compare(">="),
            BinaryOp::Add => Operator::Arithmetic(Arithmetic::Add),
            BinaryOp::Sub => Operator::Arithmetic(Arithmetic::Sub),
            BinaryOp::Mul => Operator::Arithmetic(Arithmetic::Mul),
            BinaryOp::Div => Operator::Arithmetic(Arithmetic::Div),
            BinaryOp::Rem => Operator::Arithmetic(Arithmetic::Rem),
            BinaryOp::BitAnd => Operator::Arithmetic(Arithmetic::BitAnd),
            BinaryOp::BitOr => Operator::Arithmetic(Arithmetic::BitOr),
            BinaryOp::BitXor => Operator::Arithmetic(Arithmetic::BitXor),
            BinaryOp::Shl => Operator::Arithmetic(Arithmetic::Shl),
            BinaryOp::Shr => Operator::Arithmetic(Arithmetic::Shr),
        }
    }
}

/// `value`, of `ty`, read through each `&mut` of a value that is no object it is, unless it is the
/// `inout` place itself: a shared borrow of a primitive is the primitive.
fn read_through(value: SwiftExpression, ty: &Type, placed: bool) -> SwiftExpression {
    match ty {
        Type::Reference {
            mutable: true,
            pointee,
        } if !mutable_reference_is_object(pointee) => {
            let read = if placed { value } else { value.member("value") };
            read_through(read, pointee, false)
        }
        Type::Reference { pointee, .. } => read_through(value, pointee, placed),
        Type::Unit
        | Type::Never
        | Type::Bool
        | Type::Char
        | Type::Str
        | Type::Int(_)
        | Type::Float(_)
        | Type::Parameter(_)
        | Type::Projection { .. }
        | Type::Tuple(_)
        | Type::Array { .. }
        | Type::Slice(_)
        | Type::Function { .. }
        | Type::TraitObject(_)
        | Type::Adt(..)
        | Type::Std(..)
        | Type::RawPointer { .. }
        | Type::Host(_) => value,
    }
}

pub(crate) fn infix(
    operator: &'static str,
    lhs: SwiftExpression,
    rhs: SwiftExpression,
) -> SwiftExpression {
    SwiftExpression::Binary {
        operator,
        lhs: Box::new(lhs),
        rhs: Box::new(rhs),
    }
}

/// The method of the trait `op` is, as its witness names it.
pub(crate) fn operator_method(op: BinaryOp) -> &'static str {
    match op {
        BinaryOp::Add => "add",
        BinaryOp::Sub => "sub",
        BinaryOp::Mul => "mul",
        BinaryOp::Div => "div",
        BinaryOp::Rem => "rem",
        BinaryOp::BitAnd => "bitand",
        BinaryOp::BitOr => "bitor",
        BinaryOp::BitXor => "bitxor",
        BinaryOp::Shl => "shl",
        BinaryOp::Shr => "shr",
        BinaryOp::Eq => "eq",
        BinaryOp::Ne => "ne",
        BinaryOp::Lt => "lt",
        BinaryOp::Le => "le",
        BinaryOp::Gt => "gt",
        BinaryOp::Ge => "ge",
    }
}

/// The method of the compound assignment trait of `op`, as its witness names it: `addAssign`.
pub(crate) fn assign_method(op: BinaryOp) -> String {
    format!("{}Assign", operator_method(op))
}

/// The method of the trait `op` is, as its witness names it.
pub(crate) fn unary_method(op: UnaryOp) -> &'static str {
    match op {
        UnaryOp::Neg => "neg",
        UnaryOp::Not => "not",
    }
}

/// Whether an operator of operands of `types` is the method of the witness of the impl `proof`
/// selects: an impl of the crate's, or one of an operand Swift's own operators do not compute.
pub(crate) fn by_witness<'ty>(proof: &Proof, mut types: impl Iterator<Item = &'ty Type>) -> bool {
    matches!(proof.source, ProofSource::Local(_)) || types.any(|ty| Primitive::of(ty).is_none())
}

fn prefix(operator: &'static str, operand: SwiftExpression) -> SwiftExpression {
    SwiftExpression::Prefix {
        operator,
        operand: Box::new(operand),
    }
}

/// The runtime's `Integer<T>` of the integer type `int`.
pub(super) fn integer(int: IntType) -> SwiftExpression {
    SwiftExpression::TypeName(SwiftType::Named {
        path: vec![
            crate::runtime::MODULE.to_owned(),
            Runtime::Integer.as_str().to_owned(),
        ],
        arguments: vec![types::integer(int)],
    })
}

/// A binary operator applied: what `binary` lowers.
pub(crate) struct BinaryOperation<'ir> {
    pub(crate) op: BinaryOp,
    pub(crate) lhs: &'ir Expression,
    pub(crate) rhs: &'ir Expression,
    /// The impl of the operator's trait, where the operator is a trait's.
    pub(crate) proof: Option<&'ir Proof>,
    pub(crate) caller: Option<CallerLocation>,
}

impl<'ir> Lowering<'ir, '_> {
    /// How the item being lowered computes integers that overflow.
    pub(crate) fn overflow(&self) -> Overflow {
        self.module.decided(self.item).overflow
    }

    pub(crate) fn binary(
        &mut self,
        operation: BinaryOperation<'ir>,
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        let BinaryOperation {
            op,
            lhs,
            rhs,
            proof,
            caller,
        } = operation;
        let primitive = Primitive::of(&lhs.ty).filter(|_| Primitive::of(&rhs.ty).is_some());
        if matches!(lhs.ty, Type::Function { .. })
            && let Operator::Compare(operator) = Operator::of(op)
        {
            let mut values = self.operands([lhs, rhs].into_iter(), out)?.into_iter();
            let left = values.next()?;
            let right = values.next()?;
            self.caller_consumed |= caller.is_some();
            return Some(infix(
                operator,
                self.function_address(left, &lhs.ty, span)?,
                self.function_address(right, &rhs.ty, span)?,
            ));
        }
        if let Type::RawPointer { pointee, .. } = &lhs.ty {
            self.caller_consumed |= caller.is_some();
            let layouts = proof.and_then(|proof| proof.layouts);
            return self.pointer_comparison(op, (lhs, rhs), (pointee, layouts), span, out);
        }
        let witnessed = proof.filter(|proof| by_witness(proof, [&lhs.ty, &rhs.ty].into_iter()));
        if let Some(proof) = witnessed {
            let witness = self.witness(proof, span)?;
            let values = self.operands([lhs, rhs].into_iter(), out)?;
            let mut arguments: Vec<_> = values.into_iter().map(Argument::unlabelled).collect();
            if let Some(caller) = caller {
                arguments.push(Argument {
                    label: Some("at".to_owned()),
                    value: self.caller_location(caller, span)?,
                });
            }
            return Some(
                witness
                    .member(operator_method(op))
                    .call_with(arguments)
                    .tried(),
            );
        }
        let Some(primitive) = primitive else {
            self.module.error(
                span,
                "rydshift: a non-primitive binary operator without its trait proof",
            );
            return None;
        };
        // `PartialEq` and `PartialOrd` of a `&mut` compare what it refers to, which its `MutRef`
        // holds and an `inout` parameter is.
        let placed = [lhs, rhs].map(|operand| self.inout_reference(operand, span).is_some());
        let mut values = self.operands([lhs, rhs].into_iter(), out)?.into_iter();
        let (Some(left), Some(right)) = (values.next(), values.next()) else {
            self.module
                .error(span, "rydshift: an operator with other than two operands");
            return None;
        };
        let [left_placed, right_placed] = placed;
        let (left, right) = (
            read_through(left, &lhs.ty, left_placed),
            read_through(right, &rhs.ty, right_placed),
        );
        match Operator::of(op) {
            // A float's comparison is the runtime's, which Swift does not judge by its operands.
            Operator::Compare(_) if let Primitive::Float(float) = primitive => {
                self.caller_consumed |= caller.is_some();
                Some(
                    SwiftExpression::TypeName(Runtime::Floating.ty(vec![types::float(float)]))
                        .member(operator_method(op))
                        .call(vec![left, right]),
                )
            }
            Operator::Compare(operator) => {
                self.caller_consumed |= caller.is_some();
                Some(infix(operator, left, right))
            }
            Operator::Arithmetic(arithmetic) => {
                if !matches!(primitive, Primitive::Int(_)) {
                    self.caller_consumed |= caller.is_some();
                }
                self.arithmetic(arithmetic, left, right, primitive, caller, span)
            }
        }
    }

    /// `left op right` of values of `primitive`, both already evaluated.
    fn arithmetic(
        &mut self,
        op: Arithmetic,
        left: SwiftExpression,
        right: SwiftExpression,
        primitive: Primitive,
        caller: Option<CallerLocation>,
        span: SpanId,
    ) -> Option<SwiftExpression> {
        if !matches!(primitive, Primitive::Int(_)) {
            self.caller_consumed |= caller.is_some();
        }
        match primitive {
            Primitive::Int(int) => self.integer_arithmetic(op, left, right, int, caller, span),
            Primitive::Float(_) => match op {
                Arithmetic::Add => Some(infix("+", left, right)),
                Arithmetic::Sub => Some(infix("-", left, right)),
                Arithmetic::Mul => Some(infix("*", left, right)),
                Arithmetic::Div => Some(infix("/", left, right)),
                // Rust's `%` of floats is the remainder of a division truncated toward zero.
                Arithmetic::Rem => Some(
                    left.member("truncatingRemainder")
                        .call_labelled("dividingBy", right),
                ),
                Arithmetic::BitAnd
                | Arithmetic::BitOr
                | Arithmetic::BitXor
                | Arithmetic::Shl
                | Arithmetic::Shr => {
                    self.module.error(
                        span,
                        "rydshift: rustc type-checked a bitwise or shift operator on floats",
                    );
                    None
                }
            },
            // Both operands are already evaluated, so neither of these skips one.
            Primitive::Bool => match op {
                Arithmetic::BitAnd => Some(infix("&&", left, right)),
                Arithmetic::BitOr => Some(infix("||", left, right)),
                Arithmetic::BitXor => Some(infix("!=", left, right)),
                Arithmetic::Add
                | Arithmetic::Sub
                | Arithmetic::Mul
                | Arithmetic::Div
                | Arithmetic::Rem
                | Arithmetic::Shl
                | Arithmetic::Shr => {
                    self.module.error(
                        span,
                        "rydshift: rustc type-checked arithmetic or a shift on `bool`",
                    );
                    None
                }
            },
            Primitive::Char | Primitive::Unit => {
                self.module.error(
                    span,
                    "rydshift: rustc type-checked arithmetic on `char` or `()`",
                );
                None
            }
        }
    }

    /// `op operand` of a call of `Neg::neg` or `Not::not`, by the impl `proof` selects.
    pub(crate) fn unary_by(
        &mut self,
        op: UnaryOp,
        operand: &'ir Expression,
        proof: &'ir Proof,
        caller: Option<CallerLocation>,
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        if !by_witness(proof, std::iter::once(&operand.ty)) {
            return self.unary(op, operand, caller, span, out);
        }
        let witness = self.witness(proof, span)?;
        let value = self.value(operand, out)?;
        let called = witness.member(unary_method(op)).call(vec![value]).tried();
        match caller {
            Some(caller) => self.hand_runtime_caller(called, caller, span),
            None => Some(called),
        }
    }

    pub(crate) fn unary(
        &mut self,
        op: UnaryOp,
        operand: &'ir Expression,
        caller: Option<CallerLocation>,
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        let Some(primitive) = Primitive::of(&operand.ty) else {
            self.module.error(
                span,
                "rydshift: a non-primitive unary operator without its trait proof",
            );
            return None;
        };
        let value = self.value(operand, out)?;
        match (op, primitive) {
            (UnaryOp::Not, Primitive::Bool) => Some(prefix("!", value)),
            (UnaryOp::Not, Primitive::Int(_)) => Some(prefix("~", value)),
            (UnaryOp::Neg, Primitive::Int(int)) => Some(match self.overflow() {
                Overflow::Checked => {
                    let Some(caller) = caller else {
                        self.module.error(
                            span,
                            "rydshift: a checked operator without its caller location",
                        );
                        return None;
                    };
                    integer(int)
                        .member("neg")
                        .call_with(vec![
                            Argument::unlabelled(value),
                            Argument {
                                label: Some("at".to_owned()),
                                value: self.caller_location(caller, span)?,
                            },
                        ])
                        .tried()
                }
                Overflow::Wrapping | Overflow::Unchecked => {
                    self.caller_consumed |= caller.is_some();
                    infix(
                        "&-",
                        SwiftExpression::Typed {
                            literal: Literal::Integer {
                                magnitude: 0,
                                negative: false,
                            },
                            ty: types::integer(int),
                        },
                        value,
                    )
                }
            }),
            (UnaryOp::Neg, Primitive::Float(_)) => {
                self.caller_consumed |= caller.is_some();
                Some(prefix("-", value))
            }
            (UnaryOp::Not, Primitive::Float(_) | Primitive::Char | Primitive::Unit)
            | (UnaryOp::Neg, Primitive::Bool | Primitive::Char | Primitive::Unit) => {
                self.module.error(
                    span,
                    "rydshift: rustc type-checked an unavailable primitive unary operator",
                );
                None
            }
        }
    }

    /// `place op value` for a compound assignment, `place` evaluated after `value`.
    pub(crate) fn combine(
        &mut self,
        op: BinaryOp,
        place: SwiftExpression,
        value: SwiftExpression,
        ty: &Type,
        caller: Option<CallerLocation>,
        span: SpanId,
    ) -> Option<SwiftExpression> {
        let Some(primitive) = Primitive::of(ty) else {
            self.module.error(
                span,
                "rydshift: a direct compound assignment was not primitive",
            );
            return None;
        };
        match Operator::of(op) {
            Operator::Arithmetic(arithmetic) => {
                self.arithmetic(arithmetic, place, value, primitive, caller, span)
            }
            Operator::Compare(_) => {
                self.module
                    .error(span, "rydshift: a compound assignment of a comparison");
                None
            }
        }
    }
}
