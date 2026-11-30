//! Whether code can throw, where a `do` whose body cannot has a `catch` Swift warns of.

use super::{Expression, Statement, Thrown};

/// Which throws code is asked about: every one, or all but a panic's, which a program that
/// aborts on a panic never throws.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Counted {
    Every,
    ButPanics,
}

/// Whether running `statements` can throw out of them. A closure's body throws only when it is
/// called, which is a `try` of its own.
pub fn may_throw(statements: &[Statement]) -> bool {
    throws_counted(statements, Counted::Every)
}

/// Whether running `statements` can throw what `counted` counts out of them.
pub fn throws_counted(statements: &[Statement], counted: Counted) -> bool {
    statements
        .iter()
        .any(|statement| statement_throws(statement, counted))
}

/// Whether evaluating `expression` can throw.
pub fn expression_throws(expression: &Expression) -> bool {
    expression_throws_counted(expression, Counted::Every)
}

fn statement_throws(statement: &Statement, counted: Counted) -> bool {
    let may_throw = |statements: &[Statement]| throws_counted(statements, counted);
    let expression_throws =
        |expression: &Expression| expression_throws_counted(expression, counted);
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
        // What the `catch` runs throws out of the `do`; what the body throws is caught. A catch
        // runs only where the body throws what is counted.
        Statement::Do { body, catch, .. } => match catch {
            Some(catch) => may_throw(body) && may_throw(&catch.body),
            None => may_throw(body),
        },
    }
}

/// Whether evaluating `expression` can throw what `counted` counts.
pub fn expression_throws_counted(expression: &Expression, counted: Counted) -> bool {
    let expression_throws =
        |expression: &Expression| expression_throws_counted(expression, counted);
    match expression {
        Expression::Try { thrown, value } => match (counted, thrown) {
            (Counted::Every, _) | (Counted::ButPanics, Thrown::Cancellation | Thrown::Platform) => {
                true
            }
            (Counted::ButPanics, Thrown::Panic) => expression_throws(value),
        },
        Expression::Member(base, _)
        | Expression::Forced(base)
        | Expression::Whole(base)
        | Expression::InOut(base) => expression_throws(base),
        Expression::Cast { value, .. }
        | Expression::FunctionValue { value, .. }
        | Expression::Contextual(value)
        | Expression::Await(value) => expression_throws(value),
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
        Expression::Tuple(parts) | Expression::Array(parts) => parts.iter().any(&expression_throws),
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
