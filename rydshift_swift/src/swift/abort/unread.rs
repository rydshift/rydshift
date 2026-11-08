//! What a `catch` taken out leaves behind: a binding only it read, to drop what the binding
//! holds as a panic unwound, which Swift would warn is never read.

use std::collections::BTreeSet;

use super::super::bodies::rewrite_bodies;
use super::super::names::{Access, Locals, statement_names};
use super::super::{Expression, Statement};

/// `body` with each binding it declares and nothing in it reads written to `_`: a `let` binds
/// `_`, a `var` becomes a `let _` of what it is made with, each write of it is one to `_`, and a
/// declaration with no value goes. The values are still made where Rust makes them. The body of
/// each closure and local function in it is rewritten as its own.
pub(super) fn unread(mut body: Vec<Statement>) -> Vec<Statement> {
    rewrite_bodies(&mut body, &mut unread);
    let mut read = BTreeSet::new();
    statement_names(&body, Locals::Walked, &mut |name, access| {
        if access == Access::Read {
            read.insert(name.to_owned());
        }
    });
    let mut declared = BTreeSet::new();
    declarations(&body, &mut declared);
    let unread: BTreeSet<String> = declared.difference(&read).cloned().collect();
    if unread.is_empty() {
        return body;
    }
    unbound(body, &unread)
}

/// The names `body` declares with `let` or `var`, in any block of it; a closure's and a local
/// function's are their own.
fn declarations(body: &[Statement], declared: &mut BTreeSet<String>) {
    for statement in body {
        match statement {
            Statement::Let { name, .. } | Statement::Var { name, .. } => {
                if name != "_" {
                    declared.insert(name.clone());
                }
            }
            Statement::If {
                then, otherwise, ..
            } => {
                declarations(then, declared);
                declarations(otherwise.as_deref().unwrap_or_default(), declared);
            }
            Statement::Switch { cases, default, .. } => {
                for (_, case) in cases {
                    declarations(case, declared);
                }
                declarations(default, declared);
            }
            Statement::IfAvailable {
                then, otherwise, ..
            } => {
                declarations(then, declared);
                declarations(otherwise, declared);
            }
            Statement::Loop { body, .. }
            | Statement::ForIn { body, .. }
            | Statement::WhileLet { body, .. }
            | Statement::IfCase { then: body, .. }
            | Statement::Defer(body) => declarations(body, declared),
            Statement::Do { body, catch, .. } => {
                declarations(body, declared);
                if let Some(catch) = catch {
                    declarations(&catch.body, declared);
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

/// `body` with each binding `unread` names, and each write of it, made of `_`.
fn unbound(body: Vec<Statement>, unread: &BTreeSet<String>) -> Vec<Statement> {
    body.into_iter()
        .filter_map(|statement| bound(statement, unread))
        .collect()
}

fn bound(statement: Statement, unread: &BTreeSet<String>) -> Option<Statement> {
    Some(match statement {
        Statement::Let { name, ty, value } | Statement::Var { name, ty, value }
            if unread.contains(&name) =>
        {
            let value = value?;
            Statement::Let {
                name: "_".to_owned(),
                ty,
                value: Some(value),
            }
        }
        Statement::Assign {
            target: Expression::Name(name),
            value,
        } if unread.contains(&name) => Statement::Assign {
            target: Expression::name("_"),
            value,
        },
        Statement::If {
            condition,
            then,
            otherwise,
        } => Statement::If {
            condition,
            then: unbound(then, unread),
            otherwise: otherwise.map(|otherwise| unbound(otherwise, unread)),
        },
        Statement::Switch {
            value,
            cases,
            default,
        } => Statement::Switch {
            value,
            cases: cases
                .into_iter()
                .map(|(literal, case)| (literal, unbound(case, unread)))
                .collect(),
            default: unbound(default, unread),
        },
        Statement::Loop { label, body } => Statement::Loop {
            label,
            body: unbound(body, unread),
        },
        Statement::ForIn {
            label,
            name,
            ty,
            sequence,
            body,
        } => Statement::ForIn {
            label,
            name,
            ty,
            sequence,
            body: unbound(body, unread),
        },
        Statement::WhileLet {
            label,
            name,
            ty,
            value,
            body,
        } => Statement::WhileLet {
            label,
            name,
            ty,
            value,
            body: unbound(body, unread),
        },
        Statement::IfCase {
            case,
            bindings,
            value,
            then,
        } => Statement::IfCase {
            case,
            bindings,
            value,
            then: unbound(then, unread),
        },
        Statement::IfAvailable {
            platform,
            version,
            then,
            otherwise,
        } => Statement::IfAvailable {
            platform,
            version,
            then: unbound(then, unread),
            otherwise: unbound(otherwise, unread),
        },
        Statement::Do { label, body, catch } => Statement::Do {
            label,
            body: unbound(body, unread),
            catch,
        },
        Statement::Defer(body) => Statement::Defer(unbound(body, unread)),
        Statement::Let { .. }
        | Statement::Var { .. }
        | Statement::Expression(_)
        | Statement::Assign { .. }
        | Statement::Return(_)
        | Statement::Throw(_)
        | Statement::Break(_)
        | Statement::Continue(_)
        | Statement::Local(_)
        | Statement::Suspend { .. } => statement,
    })
}
