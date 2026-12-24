//! A constant computed of the const parameters in scope, as `N + 1` or `dbl(N)` is under
//! `generic_const_exprs`: an enum generic at the kinds of those parameters, whose value is the
//! operation over theirs, or the body rustc keeps of it, lowered as any body is, generic at the
//! layouts the code it is written in is handed too. rustc rejects a computation that overflows,
//! divides by zero, shifts out of range or panics where it evaluates it, which it does for every
//! instance the program has, so no value the enum gives panics.

use rydshift_ir::body::Block;
use rydshift_ir::call::{ComputedKey, ConstKey};
use rydshift_ir::expression::{Expression, ExpressionKind, GivenConstant, Literal};
use rydshift_ir::operator::{BinaryOp, UnaryOp};
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use rydshift_ir::ComputedConst;

use super::{HandedConst, HeldConst, const_kind_name, scalar_literal};
use crate::SwiftCodegen;
use crate::body::operators::infix;
use crate::body::scope::CodeScope;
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
    /// The enum that gives `expression`, which `key` identifies, computed of the const
    /// parameters in scope: generic at the kind of each, and named at those where it is used.
    pub(super) fn computed_const_type(
        &self,
        expression: &Expression,
        key: &ConstKey,
        span: SpanId,
    ) -> Option<SwiftType> {
        let mut scope = Scoped::default();
        let body = if let ExpressionKind::Computed {
            key: computed,
            constants,
        } = &expression.kind
        {
            for (generic, kind) in self.handed_layout_generics() {
                scope.generics.push(generic);
                scope.arguments.push(kind);
            }
            self.computed_body(computed, constants, span)?
        } else {
            vec![Statement::Return(Some(
                self.computed_value(expression, span)?,
            ))]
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
        self.const_expression_type(
            HandedConst::Keyed(key.clone()),
            scope,
            body,
            &expression.ty,
            span,
        )
    }

    /// The value of `expression`, a constant whose body is kept apart, where code reads it: the
    /// body computed there, where the witnesses of the bounds it reads through are in scope.
    pub(crate) fn computed_read(
        &self,
        expression: &Expression,
        key: &ComputedKey,
        span: SpanId,
    ) -> Option<SwiftExpression> {
        if let ExpressionKind::Computed {
            key: computed,
            constants,
        } = &expression.kind
        {
            return Some(
                SwiftExpression::Closure {
                    params: Vec::new(),
                    throws: None,
                    output: self.swift_type(&expression.ty, Some(span))?,
                    body: self.computed_body(computed, constants, span)?,
                }
                .call(Vec::new()),
            );
        }
        Some(
            SwiftExpression::TypeName(self.computed_const_type(
                expression,
                &ConstKey::Computed(key.clone()),
                span,
            )?)
            .member("value")
            .call(Vec::new()),
        )
    }

    /// What gives the value of the constant `key`: its body, lowered as the item it is written
    /// in lowers it, each const parameter of that item what `constants` gives it.
    fn computed_body(
        &self,
        key: &ComputedKey,
        constants: &[GivenConstant],
        span: SpanId,
    ) -> Option<Vec<Statement>> {
        let computed = match self.context.krate.computed_constant(key) {
            Ok(Some(computed)) => computed,
            Ok(None) => {
                self.error(
                    span,
                    "rydshift: a computed constant of which no module keeps the body",
                );
                return None;
            }
            Err(message) => {
                self.error(span, message);
                return None;
            }
        };
        let mut held = constants
            .iter()
            .map(|given| {
                Some((
                    given.param.clone(),
                    HeldConst::Kind {
                        kind: self.const_argument_kind(&given.argument, span)?,
                        ty: given.ty.clone(),
                    },
                ))
            })
            .collect::<Option<Vec<_>>>()?;
        let outer = self.consts.borrow().clone();
        held.extend(outer.iter().cloned());
        self.consts.replace(held);
        let body = self.lowered_constant(computed);
        self.consts.replace(outer);
        body
    }

    /// The body of `computed`, which panics nowhere rustc evaluated it.
    fn lowered_constant(&self, computed: &'ir ComputedConst) -> Option<Vec<Statement>> {
        let mut lowering = Lowering::new(self, &computed.body, computed.item);
        lowering.returns_addressed = self.held_reference(&computed.body.value.ty);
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
        if let ExpressionKind::Computed { key, .. } = &expression.kind {
            return self.computed_read(expression, key, span);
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
            return self.cast_value(
                value,
                &operand.ty,
                &expression.ty,
                CodeScope::default(),
                span,
            );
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
