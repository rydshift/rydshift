//! The methods of an async body's machine that throw the cancellation of its future: each that
//! reads the resumption, and each that calls one, as a step calls the method of its state and
//! that method a local function of the body lifted onto the machine. Each keeps what it throws,
//! and so does each `try` of a call of one.

use std::collections::BTreeSet;

use super::super::{Declaration, Expression, Function, Statement, Thrown};

/// `members`, a machine's, with what throws a cancellation said to.
pub(super) fn cancelling(mut members: Vec<Declaration>) -> Vec<Declaration> {
    let mut cancels = BTreeSet::new();
    let mut grew = true;
    while grew {
        grew = false;
        for declared in members.iter_mut().filter_map(method) {
            if cancels.contains(&declared.name) {
                continue;
            }
            let marked = declared
                .throws
                .as_ref()
                .is_some_and(|throws| throws.thrown == Thrown::Cancellation);
            let mut reaches = false;
            each_expression(
                declared.body.as_deref_mut().unwrap_or_default(),
                &mut |value| {
                    reaches |= cancellation(value, &cancels);
                },
            );
            if marked || reaches {
                cancels.insert(declared.name.clone());
                grew = true;
            }
        }
    }
    for declared in members.iter_mut().filter_map(method) {
        if cancels.contains(&declared.name)
            && let Some(throws) = declared.throws.as_mut()
        {
            throws.thrown = Thrown::Cancellation;
        }
        each_expression(
            declared.body.as_deref_mut().unwrap_or_default(),
            &mut |value| {
                if let Expression::Try { thrown, value } = value
                    && called(value).is_some_and(|name| cancels.contains(name))
                {
                    *thrown = Thrown::Cancellation;
                }
            },
        );
    }
    members
}

/// The method `member` declares, where it is one.
fn method(member: &mut Declaration) -> Option<&mut Function> {
    match member {
        Declaration::Private(function) | Declaration::Override(function) => Some(function),
        Declaration::MainActor(inner) => method(inner),
        Declaration::Function(_)
        | Declaration::Disfavored(_)
        | Declaration::Entry(_)
        | Declaration::Namespace { .. }
        | Declaration::Extension { .. }
        | Declaration::Conformance { .. }
        | Declaration::Struct { .. }
        | Declaration::GenericStruct { .. }
        | Declaration::Enum { .. }
        | Declaration::Stored { .. }
        | Declaration::Computed { .. }
        | Declaration::StaticComputed { .. }
        | Declaration::Initializer { .. }
        | Declaration::OverridingInitializer { .. }
        | Declaration::Static { .. }
        | Declaration::Protocol { .. }
        | Declaration::AssociatedType { .. }
        | Declaration::TypeAlias { .. }
        | Declaration::Class { .. }
        | Declaration::FinalClass { .. }
        | Declaration::Deinit(_)
        | Declaration::Witness { .. } => None,
    }
}

/// Whether `value` throws a cancellation: a `try` of one, or of a call of a method `cancels`
/// names.
fn cancellation(value: &Expression, cancels: &BTreeSet<String>) -> bool {
    let Expression::Try { thrown, value } = value else {
        return false;
    };
    *thrown == Thrown::Cancellation || called(value).is_some_and(|name| cancels.contains(name))
}

/// The name of the method or function `value` calls, where it is a call.
fn called(value: &Expression) -> Option<&String> {
    let Expression::Call { callee, .. } = value else {
        return None;
    };
    match callee.as_ref() {
        Expression::Name(name) | Expression::Member(_, name) => Some(name),
        Expression::Call { .. }
        | Expression::Try { .. }
        | Expression::Await(_)
        | Expression::Literal(_)
        | Expression::Binary { .. }
        | Expression::Prefix { .. }
        | Expression::Tuple(_)
        | Expression::Array(_)
        | Expression::TypeName(_)
        | Expression::Implicit(_)
        | Expression::SelfValue
        | Expression::SuperInit
        | Expression::Forced(_)
        | Expression::InOut(_)
        | Expression::Whole(_)
        | Expression::Subscript { .. }
        | Expression::Indexed { .. }
        | Expression::Cast { .. }
        | Expression::FunctionValue { .. }
        | Expression::Contextual(_)
        | Expression::Metatype(_)
        | Expression::Typed { .. }
        | Expression::Closure { .. }
        | Expression::Asynchronous { .. } => None,
    }
}

/// Hands `visit` every expression of `body`, each before what it is made of, a closure's body
/// and a local function's included.
fn each_expression(body: &mut [Statement], visit: &mut impl FnMut(&mut Expression)) {
    for statement in body {
        match statement {
            Statement::Let { value, .. } | Statement::Var { value, .. } => {
                if let Some(value) = value {
                    expression(value, visit);
                }
            }
            Statement::Expression(value) | Statement::Throw(value) => expression(value, visit),
            Statement::Assign { target, value } => {
                expression(target, visit);
                expression(value, visit);
            }
            Statement::Return(value) => {
                if let Some(value) = value {
                    expression(value, visit);
                }
            }
            Statement::If {
                condition,
                then,
                otherwise,
            } => {
                expression(condition, visit);
                each_expression(then, visit);
                each_expression(otherwise.as_deref_mut().unwrap_or_default(), visit);
            }
            Statement::Switch {
                value,
                cases,
                default,
            } => {
                expression(value, visit);
                for (_, case) in cases {
                    each_expression(case, visit);
                }
                each_expression(default, visit);
            }
            Statement::IfAvailable {
                then, otherwise, ..
            } => {
                each_expression(then, visit);
                each_expression(otherwise, visit);
            }
            Statement::Loop { body, .. } | Statement::Defer(body) => each_expression(body, visit),
            Statement::ForIn { sequence, body, .. } => {
                expression(sequence, visit);
                each_expression(body, visit);
            }
            Statement::WhileLet { value, body, .. }
            | Statement::IfCase {
                value, then: body, ..
            } => {
                expression(value, visit);
                each_expression(body, visit);
            }
            Statement::Do { body, catch, .. } => {
                each_expression(body, visit);
                if let Some(catch) = catch {
                    each_expression(&mut catch.body, visit);
                }
            }
            Statement::Local(function) => {
                each_expression(function.body.as_deref_mut().unwrap_or_default(), visit);
            }
            Statement::Break(_) | Statement::Continue(_) | Statement::Suspend { .. } => {}
        }
    }
}

fn expression(value: &mut Expression, visit: &mut impl FnMut(&mut Expression)) {
    visit(value);
    match value {
        Expression::Member(base, _)
        | Expression::Try { value: base, .. }
        | Expression::Await(base)
        | Expression::Forced(base)
        | Expression::InOut(base)
        | Expression::Whole(base) => expression(base, visit),
        Expression::Call { callee, arguments } => {
            expression(callee, visit);
            for argument in arguments {
                expression(&mut argument.value, visit);
            }
        }
        Expression::Binary { lhs, rhs, .. } => {
            expression(lhs, visit);
            expression(rhs, visit);
        }
        Expression::Prefix { operand, .. } => expression(operand, visit),
        Expression::Tuple(parts) | Expression::Array(parts) => {
            for part in parts {
                expression(part, visit);
            }
        }
        Expression::Subscript { base, index } => {
            expression(base, visit);
            expression(index, visit);
        }
        Expression::Indexed { base, arguments } => {
            expression(base, visit);
            for argument in arguments {
                expression(&mut argument.value, visit);
            }
        }
        Expression::Cast { value, .. }
        | Expression::FunctionValue { value, .. }
        | Expression::Contextual(value) => expression(value, visit),
        Expression::Closure { body, .. } | Expression::Asynchronous { body, .. } => {
            each_expression(body, visit);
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
