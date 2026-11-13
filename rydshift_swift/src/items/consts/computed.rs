//! A constant computed of the const parameters in scope, as `N + 1` is under
//! `generic_const_exprs`: an enum generic at the kinds of those parameters, whose value is the
//! operation over theirs. rustc rejects a computation that overflows, divides by zero or shifts
//! out of range where it evaluates it, so Swift's own operators give every value one reaches.

use rydshift_ir::body::Block;
use rydshift_ir::expression::{Expression, ExpressionKind, Literal};
use rydshift_ir::operator::{BinaryOp, UnaryOp};
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use super::{HeldConst, const_kind_name, scalar_literal};
use crate::SwiftCodegen;
use crate::body::operators::infix;
use crate::runtime::Runtime;
use crate::swift::{
    Expression as SwiftExpression, Generic, Relation, Requirement, Type as SwiftType,
};

/// The const parameters in scope an enum that gives a constant is generic at: its own type
/// parameters, what each gives, and the kinds that name it where it is used.
#[derive(Default)]
pub(super) struct Scoped {
    pub(super) generics: Vec<Generic>,
    pub(super) requirements: Vec<Requirement>,
    pub(super) arguments: Vec<SwiftType>,
}

/// Whether `expression` is a literal or a product of them, which reads no const parameter.
pub(super) fn structural(expression: &Expression) -> bool {
    if let ExpressionKind::Literal(literal) = &expression.kind {
        return !matches!(literal, Literal::ConstParameter(_));
    }
    if let ExpressionKind::Tuple(parts) | ExpressionKind::Array(parts) = &expression.kind {
        return parts.iter().all(structural);
    }
    if let ExpressionKind::Borrow { place, .. } | ExpressionKind::Coerce { operand: place, .. } =
        &expression.kind
    {
        return structural(place);
    }
    if let ExpressionKind::Adt { fields, .. } = &expression.kind {
        return fields.iter().all(|(_, field)| structural(field));
    }
    false
}

/// How Swift writes `op` of operands of `ty`: a `Bool`'s `&`, `|` and `^` are its `&&`, `||` and
/// `!=`, which read both operands as Rust's do, as neither has effects.
fn operator(op: BinaryOp, ty: &Type) -> &'static str {
    let boolean = *ty == Type::Bool;
    match op {
        BinaryOp::Add => "+",
        BinaryOp::Sub => "-",
        BinaryOp::Mul => "*",
        BinaryOp::Div => "/",
        BinaryOp::Rem => "%",
        BinaryOp::BitAnd if boolean => "&&",
        BinaryOp::BitOr if boolean => "||",
        BinaryOp::BitXor if boolean => "!=",
        BinaryOp::BitAnd => "&",
        BinaryOp::BitOr => "|",
        BinaryOp::BitXor => "^",
        BinaryOp::Shl => "<<",
        BinaryOp::Shr => ">>",
        BinaryOp::Eq => "==",
        BinaryOp::Ne => "!=",
        BinaryOp::Lt => "<",
        BinaryOp::Le => "<=",
        BinaryOp::Gt => ">",
        BinaryOp::Ge => ">=",
    }
}

impl SwiftCodegen<'_> {
    /// The enum that gives `expression`, which rustc spells `key`, computed of the const
    /// parameters in scope: generic at the kind of each, and named at those where it is used.
    pub(super) fn computed_const_type(
        &self,
        expression: &Expression,
        key: &str,
        span: SpanId,
    ) -> Option<SwiftType> {
        let value = self.computed_value(expression, span)?;
        let held: Vec<_> = self.consts.borrow().clone();
        let mut scope = Scoped::default();
        for (param, HeldConst::Kind { kind, ty }) in held {
            scope.generics.push(Generic {
                name: const_kind_name(&param),
                conforms: Some(Runtime::ConstValue.ty(Vec::new())),
            });
            scope.requirements.push(Requirement {
                left: kind.clone().member("Value", Vec::new()),
                relation: Relation::Same,
                right: self.swift_type(&ty, Some(span))?,
            });
            scope.arguments.push(kind);
        }
        self.const_expression_type(key, scope, value, &expression.ty, span)
    }

    /// `expression`, an operation over const parameters and literals, as Swift computes it.
    fn computed_value(&self, expression: &Expression, span: SpanId) -> Option<SwiftExpression> {
        if let ExpressionKind::Literal(literal) = &expression.kind {
            if let Literal::ConstParameter(id) = literal {
                return self.const_value(id, span);
            }
            let value = scalar_literal(literal, &expression.ty);
            if value.is_none() {
                self.error(
                    span,
                    "rydshift: a computed constant reads a literal no const parameter's type has",
                );
            }
            return value;
        }
        if let ExpressionKind::Binary { op, lhs, rhs, .. } = &expression.kind {
            return Some(infix(
                operator(*op, &lhs.ty),
                self.computed_value(lhs, span)?,
                self.computed_value(rhs, span)?,
            ));
        }
        if let ExpressionKind::Unary { op, operand, .. } = &expression.kind {
            let prefix = match op {
                UnaryOp::Neg => "-",
                UnaryOp::Not if operand.ty == Type::Bool => "!",
                UnaryOp::Not => "~",
            };
            return Some(SwiftExpression::Prefix {
                operator: prefix,
                operand: Box::new(self.computed_value(operand, span)?),
            });
        }
        if let ExpressionKind::Cast(operand) = &expression.kind {
            let value = self.computed_value(operand, span)?;
            return self.cast_value(value, &operand.ty, &expression.ty, span);
        }
        if let ExpressionKind::Scope { value, .. } = &expression.kind {
            return self.computed_value(value, span);
        }
        if let ExpressionKind::Block(Block {
            statements,
            tail: Some(tail),
        }) = &expression.kind
            && statements.is_empty()
        {
            return self.computed_value(tail, span);
        }
        self.unsupported(
            Some(span),
            "a constant generic code computes of other than arithmetic, comparisons and casts of its const parameters",
        )
    }
}
