//! Whether code can throw, where a `do` whose body cannot has a `catch` Swift warns of.

use super::{Expression, Statement};

/// Whether running `statements` can throw out of them. A closure's body throws only when it is
/// called, which is a `try` of its own.
pub fn may_throw(statements: &[Statement]) -> bool {
    statements.iter().any(statement_throws)
}

fn statement_throws(statement: &Statement) -> bool {
    match statement {
        Statement::Let { value, .. } | Statement::Var { value, .. } => {
            value.as_ref().is_some_and(expression_throws)
        }
        Statement::Expression(value) | Statement::Return(Some(value)) => expression_throws(value),
        Statement::Assign { target, value } => {
            expression_throws(target) || expression_throws(value)
        }
        Statement::Throw(_) => true,
        // A local function throws only when it is called, which is a `try` of its own.
        Statement::Return(None)
        | Statement::Break(_)
        | Statement::Continue(_)
        | Statement::Local(_)
        | Statement::Defer(_)
        | Statement::Suspend { .. } => false,
        Statement::If {
            condition,
            then,
            otherwise,
        } => {
            expression_throws(condition)
                || may_throw(then)
                || otherwise.as_deref().is_some_and(may_throw)
        }
        Statement::Switch {
            value,
            cases,
            default,
        } => {
            expression_throws(value)
                || cases.iter().any(|(_, body)| may_throw(body))
                || may_throw(default)
        }
        Statement::Loop { body, .. } => may_throw(body),
        Statement::ForIn { sequence, body, .. } => expression_throws(sequence) || may_throw(body),
        Statement::WhileLet { value, body, .. } => expression_throws(value) || may_throw(body),
        Statement::IfCase { value, then, .. } => expression_throws(value) || may_throw(then),
        Statement::IfAvailable {
            then, otherwise, ..
        } => may_throw(then) || may_throw(otherwise),
        // What the `catch` runs throws out of the `do`; what the body throws is caught.
        Statement::Do { body, catch, .. } => match catch {
            Some(catch) => may_throw(&catch.body),
            None => may_throw(body),
        },
    }
}

/// Whether evaluating `expression` can throw.
pub fn expression_throws(expression: &Expression) -> bool {
    match expression {
        Expression::Try { .. } => true,
        Expression::Member(base, _)
        | Expression::Forced(base)
        | Expression::Whole(base)
        | Expression::InOut(base) => expression_throws(base),
        Expression::Cast { value, .. } | Expression::Await(value) => expression_throws(value),
        Expression::Indexed { base, arguments } => {
            expression_throws(base)
                || arguments
                    .iter()
                    .any(|argument| expression_throws(&argument.value))
        }
        Expression::Call { callee, arguments } => {
            expression_throws(callee)
                || arguments
                    .iter()
                    .any(|argument| expression_throws(&argument.value))
        }
        Expression::Binary { lhs, rhs, .. } => expression_throws(lhs) || expression_throws(rhs),
        Expression::Prefix { operand, .. } => expression_throws(operand),
        Expression::Tuple(parts) | Expression::Array(parts) => parts.iter().any(expression_throws),
        Expression::Subscript { base, index } => {
            expression_throws(base) || expression_throws(index)
        }
        Expression::Name(_)
        | Expression::Literal(_)
        | Expression::TypeName(_)
        | Expression::Implicit(_)
        | Expression::SelfValue
        | Expression::SuperInit
        | Expression::Metatype(_)
        | Expression::Typed { .. }
        | Expression::Closure { .. }
        | Expression::Asynchronous { .. } => false,
    }
}
