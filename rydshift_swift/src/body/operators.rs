//! Rust's operators on primitive values.

use rydshift_ir::call::{Proof, ProofSource};
use rydshift_ir::expression::Expression;
use rydshift_ir::operator::{BinaryOp, LogicalOp, Overflow, UnaryOp};
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::{FloatType, IntType, Type};

use super::Lowering;
use crate::runtime::Runtime;
use crate::swift::throws::expression_throws;
use crate::swift::{Expression as SwiftExpression, Literal, Statement, Type as SwiftType};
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
enum Arithmetic {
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

fn infix(operator: &'static str, lhs: SwiftExpression, rhs: SwiftExpression) -> SwiftExpression {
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
fn integer(int: IntType) -> SwiftExpression {
    SwiftExpression::TypeName(SwiftType::Named {
        path: vec![
            crate::runtime::MODULE.to_owned(),
            Runtime::Integer.as_str().to_owned(),
        ],
        arguments: vec![types::integer(int)],
    })
}

impl<'ir> Lowering<'ir, '_> {
    /// How the item being lowered computes integers that overflow.
    pub(crate) fn overflow(&self) -> Overflow {
        self.module.decided(self.item).overflow
    }

    pub(crate) fn binary(
        &mut self,
        op: BinaryOp,
        lhs: &'ir Expression,
        rhs: &'ir Expression,
        proof: Option<&'ir Proof>,
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        let primitive = Primitive::of(&lhs.ty).filter(|_| Primitive::of(&rhs.ty).is_some());
        let witnessed = proof.filter(|proof| by_witness(proof, [&lhs.ty, &rhs.ty].into_iter()));
        if let Some(proof) = witnessed {
            let witness = self.witness(proof, span)?;
            let values = self.operands([lhs, rhs].into_iter(), out)?;
            return Some(witness.member(operator_method(op)).call(values).tried());
        }
        let Some(primitive) = primitive else {
            return self
                .module
                .unsupported(Some(span), "an operator of this type");
        };
        let mut values = self.operands([lhs, rhs].into_iter(), out)?.into_iter();
        let (Some(left), Some(right)) = (values.next(), values.next()) else {
            self.module
                .error(span, "rydshift: an operator with other than two operands");
            return None;
        };
        match Operator::of(op) {
            // A float's comparison is the runtime's, which Swift does not judge by its operands.
            Operator::Compare(_) if let Primitive::Float(float) = primitive => Some(
                SwiftExpression::TypeName(Runtime::Floating.ty(vec![types::float(float)]))
                    .member(operator_method(op))
                    .call(vec![left, right]),
            ),
            Operator::Compare(operator) => Some(infix(operator, left, right)),
            Operator::Arithmetic(arithmetic) => {
                self.arithmetic(arithmetic, left, right, primitive, span)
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
        span: SpanId,
    ) -> Option<SwiftExpression> {
        match primitive {
            Primitive::Int(int) => Some(self.integer_arithmetic(op, left, right, int)),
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
                | Arithmetic::Shr => self
                    .module
                    .unsupported(Some(span), "this operator of floats"),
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
                | Arithmetic::Shr => self
                    .module
                    .unsupported(Some(span), "this operator of `bool`"),
            },
            Primitive::Char | Primitive::Unit => self
                .module
                .unsupported(Some(span), "arithmetic of this type"),
        }
    }

    fn integer_arithmetic(
        &mut self,
        op: Arithmetic,
        left: SwiftExpression,
        right: SwiftExpression,
        int: IntType,
    ) -> SwiftExpression {
        let checked =
            |name: &str, left, right| integer(int).member(name).call(vec![left, right]).tried();
        let wraps = match self.overflow() {
            Overflow::Checked => false,
            Overflow::Wrapping | Overflow::Unchecked => true,
        };
        match op {
            Arithmetic::Add if wraps => infix("&+", left, right),
            Arithmetic::Sub if wraps => infix("&-", left, right),
            Arithmetic::Mul if wraps => infix("&*", left, right),
            Arithmetic::Shl if wraps => integer(int).member("wrappingShl").call(vec![left, right]),
            Arithmetic::Shr if wraps => integer(int).member("wrappingShr").call(vec![left, right]),
            Arithmetic::Add => checked("add", left, right),
            Arithmetic::Sub => checked("sub", left, right),
            Arithmetic::Mul => checked("mul", left, right),
            Arithmetic::Shl => checked("shl", left, right),
            Arithmetic::Shr => checked("shr", left, right),
            // A zero divisor, and the one quotient that overflows, panic whatever the build
            // checks.
            Arithmetic::Div => checked("div", left, right),
            Arithmetic::Rem => checked("rem", left, right),
            Arithmetic::BitAnd => infix("&", left, right),
            Arithmetic::BitOr => infix("|", left, right),
            Arithmetic::BitXor => infix("^", left, right),
        }
    }

    /// `op operand` of a call of `Neg::neg` or `Not::not`, by the impl `proof` selects.
    pub(crate) fn unary_by(
        &mut self,
        op: UnaryOp,
        operand: &'ir Expression,
        proof: &'ir Proof,
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        if !by_witness(proof, std::iter::once(&operand.ty)) {
            return self.unary(op, operand, span, out);
        }
        let witness = self.witness(proof, span)?;
        let value = self.value(operand, out)?;
        Some(witness.member(unary_method(op)).call(vec![value]).tried())
    }

    pub(crate) fn unary(
        &mut self,
        op: UnaryOp,
        operand: &'ir Expression,
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        let Some(primitive) = Primitive::of(&operand.ty) else {
            return self
                .module
                .unsupported(Some(span), "an operator of this type");
        };
        let value = self.value(operand, out)?;
        match (op, primitive) {
            (UnaryOp::Not, Primitive::Bool) => Some(prefix("!", value)),
            (UnaryOp::Not, Primitive::Int(_)) => Some(prefix("~", value)),
            (UnaryOp::Neg, Primitive::Int(int)) => Some(match self.overflow() {
                Overflow::Checked => integer(int).member("neg").call(vec![value]).tried(),
                Overflow::Wrapping | Overflow::Unchecked => infix(
                    "&-",
                    SwiftExpression::Typed {
                        literal: Literal::Integer {
                            magnitude: 0,
                            negative: false,
                        },
                        ty: types::integer(int),
                    },
                    value,
                ),
            }),
            (UnaryOp::Neg, Primitive::Float(_)) => Some(prefix("-", value)),
            (UnaryOp::Not, Primitive::Float(_) | Primitive::Char | Primitive::Unit)
            | (UnaryOp::Neg, Primitive::Bool | Primitive::Char | Primitive::Unit) => {
                self.module.unsupported(Some(span), "this operator")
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
        span: SpanId,
    ) -> Option<SwiftExpression> {
        let Some(primitive) = Primitive::of(ty) else {
            return self
                .module
                .unsupported(Some(span), "a compound assignment of this type");
        };
        match Operator::of(op) {
            Operator::Arithmetic(arithmetic) => {
                self.arithmetic(arithmetic, place, value, primitive, span)
            }
            Operator::Compare(_) => {
                self.module
                    .error(span, "rydshift: a compound assignment of a comparison");
                None
            }
        }
    }
}
