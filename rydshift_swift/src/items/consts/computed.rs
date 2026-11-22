//! A constant computed of the const parameters in scope, as `N + 1` or `dbl(N)` is under
//! `generic_const_exprs`: an enum generic at the kinds of those parameters, whose value is the
//! operation over theirs, or the body rustc keeps of it, lowered as any body is, generic at the
//! layouts the code it is written in is handed too. rustc rejects a computation that overflows,
//! divides by zero, shifts out of range or panics where it evaluates it, which it does for every
//! instance the program has, so no value the enum gives panics.

use rydshift_ir::body::Block;
use rydshift_ir::expression::{Expression, ExpressionKind, Literal};
use rydshift_ir::operator::{BinaryOp, UnaryOp};
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use rydshift_ir::ComputedConst;

use super::{HeldConst, const_kind_name, scalar_literal};
use crate::SwiftCodegen;
use crate::body::operators::infix;
use crate::body::{Dest, Lowering};
use crate::runtime::Runtime;
use crate::runtime::thrown::panic_type;
use crate::swift::throws::may_throw;
use crate::swift::{
    Catch, Expression as SwiftExpression, Generic, Relation, Requirement, Statement,
    Type as SwiftType,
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

impl<'ir> SwiftCodegen<'ir> {
    /// The enum that gives `expression`, which rustc spells `key`, computed of the const
    /// parameters in scope: generic at the kind of each, and named at those where it is used.
    pub(super) fn computed_const_type(
        &self,
        expression: &Expression,
        key: &str,
        span: SpanId,
    ) -> Option<SwiftType> {
        let kept = self
            .module
            .computed
            .iter()
            .find(|computed| computed.key == key);
        let mut scope = Scoped::default();
        let body = match kept {
            Some(computed) => {
                for (generic, kind) in self.handed_layout_generics() {
                    scope.generics.push(generic);
                    scope.arguments.push(kind);
                }
                self.computed_body(computed)?
            }
            None => vec![Statement::Return(Some(
                self.computed_value(expression, span)?,
            ))],
        };
        let held: Vec<_> = self.consts.borrow().clone();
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
        self.const_expression_type(key, scope, body, &expression.ty, span)
    }

    /// What gives the value of `computed`: its body, lowered as the item it is written
    /// in lowers it, which panics nowhere rustc evaluated it.
    fn computed_body(&self, computed: &'ir ComputedConst) -> Option<Vec<Statement>> {
        let mut lowering = Lowering::new(self, &computed.body, computed.item);
        let mut body = Vec::new();
        // What follows a returned value never runs, which lowering says by giving nothing, as a
        // function's body does; what it cannot lower it reports.
        let _ = lowering.lower_into(&computed.body.value, &Dest::Return, &mut body);
        if !may_throw(&body) {
            return Some(body);
        }
        Some(vec![Statement::Do {
            label: None,
            body,
            catch: Some(Catch {
                name: "panic".to_owned(),
                thrown: panic_type(),
                // rustc evaluated the constant, so this never runs: the panic is only set aside.
                body: vec![
                    Statement::Assign {
                        target: SwiftExpression::name("_"),
                        value: SwiftExpression::name("panic"),
                    },
                    Statement::Expression(SwiftExpression::path("Swift", &["fatalError"]).call(
                        vec![SwiftExpression::Literal(crate::swift::Literal::String(
                            "a constant rustc evaluated panicked".to_owned(),
                        ))],
                    )),
                ],
            }),
        }])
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
