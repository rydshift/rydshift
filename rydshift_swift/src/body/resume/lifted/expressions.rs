//! Expression traversal for locals lifted onto an async machine.

use std::collections::BTreeSet;

use crate::swift::{Argument, Expression, Statement};

use super::{field, rewrite_statements};
use crate::swift::names::{Locals, statement_names};

pub(super) enum Use {
    Read,
    Target,
}

pub(super) fn closed_names(statements: &[Statement]) -> BTreeSet<String> {
    let mut names = BTreeSet::new();
    closed_in_statements(statements, &mut names);
    names
}

fn closed_in_statements(statements: &[Statement], names: &mut BTreeSet<String>) {
    for statement in statements {
        match statement {
            Statement::Let { value, .. } | Statement::Var { value, .. } => {
                if let Some(value) = value {
                    closed_in_expression(value, names);
                }
            }
            Statement::Expression(value) | Statement::Throw(value) => {
                closed_in_expression(value, names);
            }
            Statement::Assign { target, value } => {
                closed_in_expression(target, names);
                closed_in_expression(value, names);
            }
            Statement::Return(value) => {
                if let Some(value) = value {
                    closed_in_expression(value, names);
                }
            }
            Statement::If {
                condition,
                then,
                otherwise,
            } => {
                closed_in_expression(condition, names);
                closed_in_statements(then, names);
                closed_in_statements(otherwise.as_deref().unwrap_or_default(), names);
            }
            Statement::Switch {
                value,
                cases,
                default,
            } => {
                closed_in_expression(value, names);
                for (_, body) in cases {
                    closed_in_statements(body, names);
                }
                closed_in_statements(default, names);
            }
            Statement::IfAvailable {
                then, otherwise, ..
            } => {
                closed_in_statements(then, names);
                closed_in_statements(otherwise, names);
            }
            Statement::Loop { body, .. } | Statement::Defer(body) => {
                closed_in_statements(body, names);
            }
            Statement::ForIn { sequence, body, .. } => {
                closed_in_expression(sequence, names);
                closed_in_statements(body, names);
            }
            Statement::WhileLet { value, body, .. }
            | Statement::IfCase {
                value, then: body, ..
            } => {
                closed_in_expression(value, names);
                closed_in_statements(body, names);
            }
            Statement::Do { body, catch, .. } => {
                closed_in_statements(body, names);
                if let Some(catch) = catch {
                    closed_in_statements(&catch.body, names);
                }
            }
            Statement::Break(_)
            | Statement::Continue(_)
            | Statement::Local(_)
            | Statement::Suspend { .. } => {}
        }
    }
}

fn closed_in_expression(value: &Expression, names: &mut BTreeSet<String>) {
    let mut visit = |value: &Expression| closed_in_expression(value, names);
    match value {
        Expression::Closure { body, .. } | Expression::Asynchronous { body, .. } => {
            statement_names(body, Locals::Skipped, &mut |name, _| {
                names.insert(name.to_owned());
            });
        }
        Expression::Member(base, _)
        | Expression::Try { value: base, .. }
        | Expression::Await(base)
        | Expression::Forced(base)
        | Expression::InOut(base)
        | Expression::Whole(base) => visit(base),
        Expression::Call { callee, arguments } => {
            visit(callee);
            for argument in arguments {
                visit(&argument.value);
            }
        }
        Expression::Binary { lhs, rhs, .. } => {
            visit(lhs);
            visit(rhs);
        }
        Expression::Prefix { operand, .. } => visit(operand),
        Expression::Tuple(parts) | Expression::Array(parts) => {
            for part in parts {
                visit(part);
            }
        }
        Expression::Subscript { base, index } => {
            visit(base);
            visit(index);
        }
        Expression::Indexed { base, arguments } => {
            visit(base);
            for argument in arguments {
                visit(&argument.value);
            }
        }
        Expression::Cast { value, .. }
        | Expression::FunctionValue { value, .. }
        | Expression::Contextual(value) => visit(value),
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

pub(super) fn rewrite_expression(
    value: Expression,
    lifted: &BTreeSet<String>,
    placed: &BTreeSet<String>,
    usage: Use,
) -> Expression {
    let rewrite = |value| rewrite_expression(value, lifted, placed, Use::Read);
    let boxed =
        |value: Box<Expression>| Box::new(rewrite_expression(*value, lifted, placed, Use::Read));
    let arguments = |arguments: Vec<Argument>| {
        arguments
            .into_iter()
            .map(|Argument { label, value }| Argument {
                label,
                value: rewrite_expression(value, lifted, placed, Use::Read),
            })
            .collect()
    };
    match value {
        Expression::Name(name) if lifted.contains(&name) => {
            let saved = Expression::Forced(Box::new(field(&name)));
            if placed.contains(&name) {
                saved.member("value")
            } else if matches!(usage, Use::Target) {
                field(&name)
            } else {
                saved
            }
        }
        Expression::Member(base, member) => Expression::Member(boxed(base), member),
        Expression::Call {
            callee,
            arguments: given,
        } => Expression::Call {
            callee: boxed(callee),
            arguments: arguments(given),
        },
        Expression::Try { thrown, value } => Expression::Try {
            thrown,
            value: boxed(value),
        },
        Expression::Await(value) => Expression::Await(boxed(value)),
        Expression::Binary { operator, lhs, rhs } => Expression::Binary {
            operator,
            lhs: boxed(lhs),
            rhs: boxed(rhs),
        },
        Expression::Prefix { operator, operand } => Expression::Prefix {
            operator,
            operand: boxed(operand),
        },
        Expression::Tuple(parts) => Expression::Tuple(parts.into_iter().map(rewrite).collect()),
        Expression::Array(parts) => Expression::Array(parts.into_iter().map(rewrite).collect()),
        Expression::Forced(value) => Expression::Forced(boxed(value)),
        Expression::InOut(value) => Expression::InOut(Box::new(rewrite_expression(
            *value,
            lifted,
            placed,
            Use::Target,
        ))),
        Expression::Whole(value) => Expression::Whole(boxed(value)),
        Expression::Subscript { base, index } => Expression::Subscript {
            base: boxed(base),
            index: boxed(index),
        },
        Expression::Indexed {
            base,
            arguments: given,
        } => Expression::Indexed {
            base: boxed(base),
            arguments: arguments(given),
        },
        Expression::Cast { value, ty, cast } => Expression::Cast {
            value: boxed(value),
            ty,
            cast,
        },
        Expression::FunctionValue { value, ty } => Expression::FunctionValue {
            value: boxed(value),
            ty,
        },
        Expression::Contextual(closure) => Expression::Contextual(boxed(closure)),
        Expression::Closure {
            params,
            throws,
            output,
            body,
        } => Expression::Closure {
            params,
            throws,
            output,
            body: rewrite_statements(body, lifted, placed),
        },
        Expression::Asynchronous {
            throws,
            output,
            body,
        } => Expression::Asynchronous {
            throws,
            output,
            body: rewrite_statements(body, lifted, placed),
        },
        value @ (Expression::Name(_)
        | Expression::Literal(_)
        | Expression::TypeName(_)
        | Expression::Implicit(_)
        | Expression::SelfValue
        | Expression::SuperInit
        | Expression::Metatype(_)
        | Expression::Typed { .. }) => value,
    }
}
