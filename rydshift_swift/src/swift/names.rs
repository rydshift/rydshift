//! The names code reads or writes, each handed to what asks for them with how it is used.

use super::{Expression, Statement};

/// How code uses a name.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Access {
    /// It reads what the name holds, or a part of it.
    Read,
    /// It writes the name whole, which reads nothing of it: `name = value`.
    Written,
}

/// Whether the names of a local function's body are of the code it is declared in.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Locals {
    /// Its body is walked as the code around it is.
    Walked,
    /// It is passed over.
    Skipped,
}

/// Hands `visit` each name `statements` reads or writes, and how, a closure's body in them
/// included.
pub fn statement_names(
    statements: &[Statement],
    locals: Locals,
    visit: &mut impl FnMut(&str, Access),
) {
    for statement in statements {
        match statement {
            Statement::Let { value, .. } | Statement::Var { value, .. } => {
                if let Some(value) = value {
                    expression_names(value, locals, visit);
                }
            }
            Statement::Expression(value) | Statement::Throw(value) => {
                expression_names(value, locals, visit);
            }
            Statement::Assign { target, value } => {
                if let Expression::Name(name) = target {
                    visit(name, Access::Written);
                } else {
                    expression_names(target, locals, visit);
                }
                expression_names(value, locals, visit);
            }
            Statement::Return(value) => {
                if let Some(value) = value {
                    expression_names(value, locals, visit);
                }
            }
            Statement::If {
                condition,
                then,
                otherwise,
            } => {
                expression_names(condition, locals, visit);
                statement_names(then, locals, visit);
                statement_names(otherwise.as_deref().unwrap_or_default(), locals, visit);
            }
            Statement::Switch {
                value,
                cases,
                default,
            } => {
                expression_names(value, locals, visit);
                for (_, body) in cases {
                    statement_names(body, locals, visit);
                }
                statement_names(default, locals, visit);
            }
            Statement::IfAvailable {
                then, otherwise, ..
            } => {
                statement_names(then, locals, visit);
                statement_names(otherwise, locals, visit);
            }
            Statement::Loop { body, .. } | Statement::Defer(body) => {
                statement_names(body, locals, visit);
            }
            Statement::ForIn { sequence, body, .. } => {
                expression_names(sequence, locals, visit);
                statement_names(body, locals, visit);
            }
            Statement::WhileLet { value, body, .. }
            | Statement::IfCase {
                value, then: body, ..
            } => {
                expression_names(value, locals, visit);
                statement_names(body, locals, visit);
            }
            Statement::Do { body, catch, .. } => {
                statement_names(body, locals, visit);
                if let Some(catch) = catch {
                    statement_names(&catch.body, locals, visit);
                }
            }
            Statement::Local(function) => match locals {
                Locals::Walked => {
                    statement_names(function.body.as_deref().unwrap_or_default(), locals, visit);
                }
                Locals::Skipped => {}
            },
            Statement::Break(_) | Statement::Continue(_) | Statement::Suspend { .. } => {}
        }
    }
}

/// Hands `visit` each name `value` reads or writes, and how, a closure's body in it included.
pub fn expression_names(value: &Expression, locals: Locals, visit: &mut impl FnMut(&str, Access)) {
    match value {
        Expression::Name(name) => visit(name, Access::Read),
        Expression::Member(base, _)
        | Expression::Try { value: base, .. }
        | Expression::Await(base)
        | Expression::Forced(base)
        | Expression::InOut(base)
        | Expression::Whole(base) => expression_names(base, locals, visit),
        Expression::Call { callee, arguments } => {
            expression_names(callee, locals, visit);
            for argument in arguments {
                expression_names(&argument.value, locals, visit);
            }
        }
        Expression::Binary { lhs, rhs, .. } => {
            expression_names(lhs, locals, visit);
            expression_names(rhs, locals, visit);
        }
        Expression::Prefix { operand, .. } => expression_names(operand, locals, visit),
        Expression::Tuple(parts) | Expression::Array(parts) => {
            for part in parts {
                expression_names(part, locals, visit);
            }
        }
        Expression::Subscript { base, index } => {
            expression_names(base, locals, visit);
            expression_names(index, locals, visit);
        }
        Expression::Indexed { base, arguments } => {
            expression_names(base, locals, visit);
            for argument in arguments {
                expression_names(&argument.value, locals, visit);
            }
        }
        Expression::Cast { value, .. }
        | Expression::FunctionValue { value, .. }
        | Expression::Contextual(value) => expression_names(value, locals, visit),
        Expression::Closure { body, .. } | Expression::Asynchronous { body, .. } => {
            statement_names(body, locals, visit);
        }
        Expression::Literal(_)
        | Expression::TypeName(_)
        | Expression::Implicit(_)
        | Expression::SelfValue
        | Expression::SuperInit
        | Expression::Metatype(_)
        | Expression::Typed { .. } => {}
    }
}
