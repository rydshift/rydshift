//! What a lowered body's statements do as they run: whether they suspend, and whether they end
//! normally.

use crate::swift::Statement;

/// Whether any of `statements` suspends, or holds a statement that does.
pub(crate) fn suspends_in(statements: &[Statement]) -> bool {
    statements.iter().any(suspends)
}

/// Whether `statement` suspends, or holds a statement that does.
pub(super) fn suspends(statement: &Statement) -> bool {
    let any = |statements: &[Statement]| statements.iter().any(suspends);
    match statement {
        Statement::Suspend { .. } => true,
        Statement::If {
            then, otherwise, ..
        } => any(then) || otherwise.as_deref().is_some_and(any),
        Statement::Switch { cases, default, .. } => {
            cases.iter().any(|(_, body)| any(body)) || any(default)
        }
        Statement::IfAvailable {
            then, otherwise, ..
        } => any(then) || any(otherwise),
        Statement::Loop { body, .. }
        | Statement::ForIn { body, .. }
        | Statement::WhileLet { body, .. }
        | Statement::IfCase { then: body, .. } => any(body),
        Statement::Do { body, catch, .. } => {
            any(body) || catch.as_ref().is_some_and(|catch| any(&catch.body))
        }
        Statement::Let { .. }
        | Statement::Var { .. }
        | Statement::Expression(_)
        | Statement::Assign { .. }
        | Statement::Return(_)
        | Statement::Throw(_)
        | Statement::Break(_)
        | Statement::Continue(_)
        | Statement::Local(_)
        | Statement::Defer(_) => false,
    }
}

/// Whether `statements` never end normally: their last leaves them, or is an `if` each of whose
/// branches does, or a `do` that no `break` ends whose body does.
pub(super) fn leaves(statements: &[Statement]) -> bool {
    match statements.last() {
        Some(
            Statement::Return(_)
            | Statement::Throw(_)
            | Statement::Break(_)
            | Statement::Continue(_),
        ) => true,
        Some(Statement::If {
            then,
            otherwise: Some(otherwise),
            ..
        })
        | Some(Statement::IfAvailable {
            then, otherwise, ..
        }) => leaves(then) && leaves(otherwise),
        Some(Statement::Do {
            label: None,
            body,
            catch,
        }) => leaves(body) && catch.as_ref().is_none_or(|catch| leaves(&catch.body)),
        Some(
            Statement::If {
                otherwise: None, ..
            }
            | Statement::Switch { .. }
            | Statement::Do { label: Some(_), .. }
            | Statement::Let { .. }
            | Statement::Var { .. }
            | Statement::Expression(_)
            | Statement::Assign { .. }
            | Statement::Loop { .. }
            | Statement::ForIn { .. }
            | Statement::WhileLet { .. }
            | Statement::IfCase { .. }
            | Statement::Local(_)
            | Statement::Defer(_)
            | Statement::Suspend { .. },
        )
        | None => false,
    }
}
