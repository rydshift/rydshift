//! How many times each name is bound across a machine's methods. A name the machine saves is
//! renamed to its field wherever it is read, which is exact only where one binding has that
//! name: every read of it is then a read of that binding.

use std::collections::BTreeMap;

use crate::swift::{Argument, Expression, Function, Statement};

/// Counts each binding of `function`: its parameters and every name its body binds.
pub(super) fn count_function(function: &Function, counts: &mut BTreeMap<String, usize>) {
    for param in &function.params {
        bind(&param.name, counts);
    }
    statements(function.body.as_deref().unwrap_or_default(), counts);
}

fn bind(name: &str, counts: &mut BTreeMap<String, usize>) {
    let count = counts.entry(name.to_owned()).or_default();
    *count = count.saturating_add(1);
}

fn statements(body: &[Statement], counts: &mut BTreeMap<String, usize>) {
    for statement in body {
        match statement {
            Statement::Let { name, value, .. } | Statement::Var { name, value, .. } => {
                bind(name, counts);
                if let Some(value) = value {
                    expression(value, counts);
                }
            }
            Statement::Expression(value) | Statement::Throw(value) => expression(value, counts),
            Statement::Assign { target, value } => {
                expression(target, counts);
                expression(value, counts);
            }
            Statement::Return(value) => {
                if let Some(value) = value {
                    expression(value, counts);
                }
            }
            Statement::If {
                condition,
                then,
                otherwise,
            } => {
                expression(condition, counts);
                statements(then, counts);
                statements(otherwise.as_deref().unwrap_or_default(), counts);
            }
            Statement::Switch {
                value,
                cases,
                default,
            } => {
                expression(value, counts);
                for (_, body) in cases {
                    statements(body, counts);
                }
                statements(default, counts);
            }
            Statement::Loop { body, .. } | Statement::Defer(body) => statements(body, counts),
            Statement::ForIn {
                name,
                sequence,
                body,
                ..
            } => {
                bind(name, counts);
                expression(sequence, counts);
                statements(body, counts);
            }
            Statement::WhileLet {
                name, value, body, ..
            } => {
                bind(name, counts);
                expression(value, counts);
                statements(body, counts);
            }
            Statement::IfCase {
                bindings,
                value,
                then,
                ..
            } => {
                for name in bindings.iter().flatten() {
                    bind(name, counts);
                }
                expression(value, counts);
                statements(then, counts);
            }
            Statement::IfAvailable {
                then, otherwise, ..
            } => {
                statements(then, counts);
                statements(otherwise, counts);
            }
            Statement::Do { body, catch, .. } => {
                statements(body, counts);
                if let Some(catch) = catch {
                    bind(&catch.name, counts);
                    statements(&catch.body, counts);
                }
            }
            Statement::Local(function) => {
                bind(&function.name, counts);
                count_function(function, counts);
            }
            Statement::Suspend { into } => bind(into, counts),
            Statement::Break(_) | Statement::Continue(_) => {}
        }
    }
}

fn expression(value: &Expression, counts: &mut BTreeMap<String, usize>) {
    let arguments = |given: &[Argument], counts: &mut BTreeMap<String, usize>| {
        for argument in given {
            expression(&argument.value, counts);
        }
    };
    match value {
        Expression::Closure { params, body, .. } => {
            for (name, _) in params {
                bind(name, counts);
            }
            statements(body, counts);
        }
        Expression::Asynchronous { body, .. } => statements(body, counts),
        Expression::Member(base, _)
        | Expression::Try { value: base, .. }
        | Expression::Await(base)
        | Expression::Forced(base)
        | Expression::InOut(base)
        | Expression::Whole(base) => expression(base, counts),
        Expression::Call {
            callee,
            arguments: given,
        } => {
            expression(callee, counts);
            arguments(given, counts);
        }
        Expression::Indexed {
            base,
            arguments: given,
        } => {
            expression(base, counts);
            arguments(given, counts);
        }
        Expression::Binary { lhs, rhs, .. } => {
            expression(lhs, counts);
            expression(rhs, counts);
        }
        Expression::Prefix { operand, .. } => expression(operand, counts),
        Expression::Subscript { base, index } => {
            expression(base, counts);
            expression(index, counts);
        }
        Expression::Cast { value, .. }
        | Expression::FunctionValue { value, .. }
        | Expression::Contextual(value) => expression(value, counts),
        Expression::Tuple(parts) | Expression::Array(parts) => {
            for part in parts {
                expression(part, counts);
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
