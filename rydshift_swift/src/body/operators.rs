//! Rust's operators on primitive values.

use rydshift_ir::call::{Proof, ProofSource};
use rydshift_ir::expression::Expression;
use rydshift_ir::operator::{BinaryOp, LogicalOp, Overflow, UnaryOp};
use rydshift_ir::symbol::{SpanId, SymbolId};
use rydshift_ir::types::{IntType, Type};

use super::Lowering;
use crate::runtime::Runtime;
use crate::swift::{Expression as SwiftExpression, Literal, Statement, Type as SwiftType};
use crate::types;

/// A type whose operators Swift's own operators compute.
#[derive(Clone, Copy)]
enum Primitive {
    Int(IntType),
    Float,
    Bool,
    Char,
    Unit,
}

impl Primitive {
    fn of(ty: &Type) -> Option<Primitive> {
        match ty {
            Type::Int(int) => Some(Primitive::Int(*int)),
            Type::Float(_) => Some(Primitive::Float),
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
    fn overflow(&self) -> Overflow {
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
        let local = proof.and_then(|proof| match &proof.source {
            ProofSource::Local(implementation) => Some(*implementation),
            ProofSource::Standard
            | ProofSource::Builtin
            | ProofSource::EnclosingBound { .. }
            | ProofSource::AssociatedTypeBound { .. }
            | ProofSource::Vtable { .. }
            | ProofSource::TypeName(_)
            | ProofSource::HandedTypeName(_) => None,
        });
        if let Some(implementation) = local {
            let values = self.operands([lhs, rhs].into_iter(), out)?;
            return self.local_operator(op, implementation, values, span);
        }
        let Some(primitive) = Primitive::of(&lhs.ty) else {
            let Some(proof) = proof else {
                return self
                    .module
                    .unsupported(Some(span), "an operator of this type");
            };
            let method = match op {
                BinaryOp::Eq => "eq",
                BinaryOp::Ne => "ne",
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
                | BinaryOp::Lt
                | BinaryOp::Le
                | BinaryOp::Gt
                | BinaryOp::Ge => {
                    return self.module.unsupported(
                        Some(span),
                        "this operator of a type of the standard library",
                    );
                }
            };
            let witness = self.witness(proof, span)?;
            let values = self.operands([lhs, rhs].into_iter(), out)?;
            return Some(witness.member(method).call(values).tried());
        };
        let mut values = self.operands([lhs, rhs].into_iter(), out)?.into_iter();
        let (Some(left), Some(right)) = (values.next(), values.next()) else {
            self.module
                .error(span, "rydshift: an operator with other than two operands");
            return None;
        };
        match Operator::of(op) {
            Operator::Compare(operator) => Some(infix(operator, left, right)),
            Operator::Arithmetic(arithmetic) => {
                self.arithmetic(arithmetic, left, right, primitive, span)
            }
        }
    }

    /// `op` of `values` by the impl `implementation` of the crate's: the method of the trait
    /// the operator is, or what its trait's default method does where the impl has none.
    fn local_operator(
        &mut self,
        op: BinaryOp,
        implementation: SymbolId,
        values: Vec<SwiftExpression>,
        span: SpanId,
    ) -> Option<SwiftExpression> {
        let witness = self.local_witness(implementation, span)?;
        let defined = |name: &str| {
            self.module
                .context
                .index
                .implementation(implementation)
                .is_some_and(|found| {
                    found.functions.iter().any(|function| {
                        self.module
                            .context
                            .krate
                            .symbols
                            .get(function.symbol)
                            .is_some_and(|symbol| symbol.name == name)
                    })
                })
        };
        let method = match op {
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
            // `PartialEq::ne` is `!eq` unless the impl writes its own.
            BinaryOp::Ne if defined("ne") => "ne",
            BinaryOp::Ne => {
                return Some(prefix("!", witness.member("eq").call(values).tried()));
            }
            BinaryOp::Lt if defined("lt") => "lt",
            BinaryOp::Le if defined("le") => "le",
            BinaryOp::Gt if defined("gt") => "gt",
            BinaryOp::Ge if defined("ge") => "ge",
            BinaryOp::Lt | BinaryOp::Le | BinaryOp::Gt | BinaryOp::Ge => {
                return self
                    .module
                    .unsupported(Some(span), "a comparison by the crate's `partial_cmp`");
            }
        };
        Some(witness.member(method).call(values).tried())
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
            Primitive::Float => match op {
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
            (UnaryOp::Neg, Primitive::Float) => Some(prefix("-", value)),
            (UnaryOp::Not, Primitive::Float | Primitive::Char | Primitive::Unit)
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
        if needed.is_empty() {
            return Some(infix(operator, left, right?));
        }
        // The right operand's statements run only when the left does not decide.
        let name = self.fresh("decided");
        out.push(Statement::Var {
            name: name.clone(),
            ty: Some(SwiftType::named("Swift", &["Bool"])),
            value: Some(left),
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
