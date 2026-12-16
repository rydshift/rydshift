//! The bodies of code a pass over the syntax tree rewrites: each function's, accessor's and
//! initializer's of a declaration, and the closures and local functions code holds, each its own
//! code, which a pass over the code around them rewrites as code of its own.

use super::{Declaration, Expression, Statement};

/// Replaces the body of each closure and local function `statements` hold with what `rewrite`
/// makes of it, those nested in them left to `rewrite`.
pub(super) fn rewrite_bodies(
    statements: &mut [Statement],
    rewrite: &mut impl FnMut(Vec<Statement>) -> Vec<Statement>,
) {
    for statement in statements {
        statement_bodies(statement, rewrite);
    }
}

fn statement_bodies(
    statement: &mut Statement,
    rewrite: &mut impl FnMut(Vec<Statement>) -> Vec<Statement>,
) {
    match statement {
        Statement::Let { value, .. } | Statement::Var { value, .. } => {
            if let Some(value) = value {
                expression_bodies(value, rewrite);
            }
        }
        Statement::Expression(value) | Statement::Throw(value) => {
            expression_bodies(value, rewrite);
        }
        Statement::Return(value) => {
            if let Some(value) = value {
                expression_bodies(value, rewrite);
            }
        }
        Statement::Assign { target, value } => {
            expression_bodies(target, rewrite);
            expression_bodies(value, rewrite);
        }
        Statement::If {
            condition,
            then,
            otherwise,
        } => {
            expression_bodies(condition, rewrite);
            rewrite_bodies(then, rewrite);
            if let Some(otherwise) = otherwise {
                rewrite_bodies(otherwise, rewrite);
            }
        }
        Statement::Switch {
            value,
            cases,
            default,
        } => {
            expression_bodies(value, rewrite);
            for (_, case) in cases {
                rewrite_bodies(case, rewrite);
            }
            rewrite_bodies(default, rewrite);
        }
        Statement::ForIn { sequence, body, .. } => {
            expression_bodies(sequence, rewrite);
            rewrite_bodies(body, rewrite);
        }
        Statement::WhileLet { value, body, .. }
        | Statement::IfCase {
            value, then: body, ..
        } => {
            expression_bodies(value, rewrite);
            rewrite_bodies(body, rewrite);
        }
        Statement::IfAvailable {
            then, otherwise, ..
        } => {
            rewrite_bodies(then, rewrite);
            rewrite_bodies(otherwise, rewrite);
        }
        Statement::Loop { body, .. } | Statement::Defer(body) => rewrite_bodies(body, rewrite),
        Statement::Do { body, catch, .. } => {
            rewrite_bodies(body, rewrite);
            if let Some(catch) = catch {
                rewrite_bodies(&mut catch.body, rewrite);
            }
        }
        Statement::Local(function) => {
            if let Some(body) = function.body.take() {
                function.body = Some(rewrite(body));
            }
        }
        Statement::Break(_) | Statement::Continue(_) | Statement::Suspend { .. } => {}
    }
}

pub(super) fn expression_bodies(
    expression: &mut Expression,
    rewrite: &mut impl FnMut(Vec<Statement>) -> Vec<Statement>,
) {
    match expression {
        Expression::Closure { body, .. } | Expression::Asynchronous { body, .. } => {
            *body = rewrite(std::mem::take(body));
        }
        Expression::Try { value: base, .. }
        | Expression::Member(base, _)
        | Expression::Await(base)
        | Expression::Forced(base)
        | Expression::InOut(base)
        | Expression::Whole(base)
        | Expression::Contextual(base)
        | Expression::Cast { value: base, .. }
        | Expression::FunctionValue { value: base, .. }
        | Expression::Prefix { operand: base, .. } => expression_bodies(base, rewrite),
        Expression::Call { callee, arguments }
        | Expression::Indexed {
            base: callee,
            arguments,
        } => {
            expression_bodies(callee, rewrite);
            for argument in arguments {
                expression_bodies(&mut argument.value, rewrite);
            }
        }
        Expression::Binary { lhs, rhs, .. }
        | Expression::Subscript {
            base: lhs,
            index: rhs,
        } => {
            expression_bodies(lhs, rewrite);
            expression_bodies(rhs, rewrite);
        }
        Expression::Tuple(parts) | Expression::Array(parts) => {
            for part in parts {
                expression_bodies(part, rewrite);
            }
        }
        Expression::Name(_)
        | Expression::Literal(_)
        | Expression::TypeName(_)
        | Expression::Implicit(_)
        | Expression::SelfValue
        | Expression::SuperInit
        | Expression::Metatype(_)
        | Expression::Typed { .. } => {}
    }
}

/// Replaces each body `declaration` holds, in any declaration nested in it, with what `rewrite`
/// makes of it.
pub(super) fn rewrite_declaration_bodies(
    declaration: &mut Declaration,
    rewrite: &mut impl FnMut(Vec<Statement>) -> Vec<Statement>,
) {
    match declaration {
        Declaration::Function(function)
        | Declaration::Disfavored(function)
        | Declaration::Entry(function)
        | Declaration::Override(function)
        | Declaration::Private(function) => {
            if let Some(body) = function.body.take() {
                function.body = Some(rewrite(body));
            }
        }
        Declaration::MainActor(inner) => rewrite_declaration_bodies(inner, rewrite),
        Declaration::Namespace { members, .. }
        | Declaration::Extension { members, .. }
        | Declaration::Conformance { members, .. }
        | Declaration::Struct { members, .. }
        | Declaration::GenericStruct { members, .. }
        | Declaration::Enum { members, .. }
        | Declaration::Protocol { members, .. }
        | Declaration::Class { members, .. }
        | Declaration::FinalClass { members, .. }
        | Declaration::Witness { members, .. } => {
            for member in members {
                rewrite_declaration_bodies(member, rewrite);
            }
        }
        Declaration::Computed { get, set, .. } | Declaration::StaticComputed { get, set, .. } => {
            *get = rewrite(std::mem::take(get));
            if let Some(set) = set {
                *set = rewrite(std::mem::take(set));
            }
        }
        Declaration::Initializer { body, .. }
        | Declaration::OverridingInitializer { body, .. }
        | Declaration::Deinit(body) => *body = rewrite(std::mem::take(body)),
        // A static's value is made by a closure whose body is code as a function's is.
        Declaration::Static { value, .. } => expression_bodies(value, rewrite),
        Declaration::Stored { .. }
        | Declaration::AssociatedType { .. }
        | Declaration::TypeAlias { .. } => {}
    }
}
