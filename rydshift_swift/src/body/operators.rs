//! Rust's operators on primitive values.

use rydshift_ir::call::{Proof, ProofSource};
use rydshift_ir::expression::Expression;
use rydshift_ir::operator::{BinaryOp, LogicalOp, Overflow, UnaryOp};
use rydshift_ir::symbol::{CallerLocation, SpanId};
use rydshift_ir::types::{FloatType, IntType, Type};

use super::Lowering;
use crate::runtime::Runtime;
use crate::swift::throws::expression_throws;
use crate::swift::{
    Argument, Expression as SwiftExpression, Literal, Statement, Type as SwiftType,
};
use crate::types;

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
        let mut values = self.operands([lhs, rhs].into_iter(), out)?.into_iter();
        let (Some(left), Some(right)) = (values.next(), values.next()) else {
            self.module
                .error(span, "rydshift: an operator with other than two operands");
            return None;
        };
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

    /// `&&` and `||`, which evaluate their right operand only when the left does not decide.
    pub(crate) fn logical(
        &mut self,
        op: LogicalOp,
        lhs: &'ir Expression,
        rhs: &'ir Expression,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        let left = self.value(lhs, out)?;
        let mut needed = Vec::new();
        let right = self.value(rhs, &mut needed);
        let operator = match op {
            LogicalOp::And => "&&",
            LogicalOp::Or => "||",
        };
        // Swift's `&&` and `||` take what may throw untyped, which a function that throws a
        // `Panic` cannot: a right operand that may throw is evaluated as a statement.
        let throws = right.as_ref().is_some_and(expression_throws);
        if needed.is_empty() && !throws {
            return Some(infix(operator, left, right?));
        }
        // The right operand's statements run only when the left does not decide.
        // A right operand that diverges writes nothing.
        let name = self.fresh("decided");
        let ty = Some(SwiftType::named("Swift", &["Bool"]));
        out.push(match &right {
            Some(_) => Statement::Var {
                name: name.clone(),
                ty,
                value: Some(left),
            },
            None => Statement::Let {
                name: name.clone(),
                ty,
                value: Some(left),
            },
        });
        let undecided = match op {
            LogicalOp::And => SwiftExpression::name(&name),
            LogicalOp::Or => prefix("!", SwiftExpression::name(&name)),
        };
        if let Some(right) = right {
            needed.push(Statement::Assign {
                target: SwiftExpression::name(&name),
                value: right,
            });
        }
        out.push(Statement::If {
            condition: undecided,
            then: needed,
            otherwise: None,
        });
        Some(SwiftExpression::Name(name))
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
