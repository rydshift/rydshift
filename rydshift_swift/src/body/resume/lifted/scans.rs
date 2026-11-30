//! What each of a machine's methods declares, with the type it is written with, and which
//! names each reads.

use std::collections::{BTreeMap, BTreeSet};

use crate::swift::names::{Locals, statement_names};
use crate::swift::{Expression, Statement, Type};

pub(super) fn declarations(
    statements: &[Statement],
    owner: usize,
    declared: &mut BTreeMap<String, (usize, Option<Type>)>,
) {
    for statement in statements {
        match statement {
            Statement::Let { name, ty, value } | Statement::Var { name, ty, value } => {
                let ty = ty
                    .clone()
                    .or_else(|| value.as_ref().and_then(inferred_type));
                declared.insert(name.clone(), (owner, ty));
            }
            Statement::If {
                then, otherwise, ..
            } => {
                declarations(then, owner, declared);
                declarations(otherwise.as_deref().unwrap_or_default(), owner, declared);
            }
            Statement::Switch { cases, default, .. } => {
                for (_, body) in cases {
                    declarations(body, owner, declared);
                }
                declarations(default, owner, declared);
            }
            Statement::IfAvailable {
                then, otherwise, ..
            } => {
                declarations(then, owner, declared);
                declarations(otherwise, owner, declared);
            }
            Statement::Loop { body, .. }
            | Statement::ForIn { body, .. }
            | Statement::WhileLet { body, .. }
            | Statement::IfCase { then: body, .. }
            | Statement::Defer(body) => declarations(body, owner, declared),
            Statement::Do { body, catch, .. } => {
                declarations(body, owner, declared);
                if let Some(catch) = catch {
                    declared.insert(catch.name.clone(), (owner, Some(catch.thrown.clone())));
                    declarations(&catch.body, owner, declared);
                }
            }
            Statement::Expression(_)
            | Statement::Assign { .. }
            | Statement::Return(_)
            | Statement::Throw(_)
            | Statement::Break(_)
            | Statement::Continue(_)
            | Statement::Local(_)
            | Statement::Suspend { .. } => {}
        }
    }
}

fn inferred_type(value: &Expression) -> Option<Type> {
    match value {
        Expression::Typed { ty, .. }
        | Expression::Cast { ty, .. }
        | Expression::FunctionValue { ty, .. } => Some(ty.clone()),
        Expression::Call { callee, .. } => match callee.as_ref() {
            Expression::TypeName(ty) => Some(ty.clone()),
            Expression::Name(_)
            | Expression::Member(..)
            | Expression::Call { .. }
            | Expression::Try { .. }
            | Expression::Await(_)
            | Expression::Literal(_)
            | Expression::Binary { .. }
            | Expression::Prefix { .. }
            | Expression::Tuple(_)
            | Expression::Array(_)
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
        },
        Expression::Tuple(parts) => parts
            .iter()
            .map(inferred_type)
            .collect::<Option<Vec<_>>>()
            .map(Type::Tuple),
        Expression::Name(_)
        | Expression::Member(..)
        | Expression::Try { .. }
        | Expression::Await(_)
        | Expression::Literal(_)
        | Expression::Binary { .. }
        | Expression::Prefix { .. }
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
        | Expression::Metatype(_)
        | Expression::Closure { .. }
        | Expression::Contextual(_)
        | Expression::Asynchronous { .. } => None,
    }
}

/// Records `owner` as a user of each name `statements` reads or writes.
pub(super) fn uses(
    statements: &[Statement],
    owner: usize,
    used: &mut BTreeMap<String, BTreeSet<usize>>,
) {
    statement_names(statements, Locals::Skipped, &mut |name, _| {
        used.entry(name.to_owned()).or_default().insert(owner);
    });
}
