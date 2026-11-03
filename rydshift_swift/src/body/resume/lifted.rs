//! Locals and local functions that outlive one async step, lifted onto its machine.

use std::collections::{BTreeMap, BTreeSet};

use crate::runtime::Runtime;
use crate::swift::{Catch, Declaration, Expression, Function, Param, Statement, Type};

mod binders;
mod expressions;
mod scans;

use expressions::{Use, closed_names, rewrite_expression};
use scans::{declarations, uses};

/// Why the machine cannot save a local the body keeps across a suspension.
pub(in crate::body) enum Unsaved {
    /// The lowering wrote no Swift type for it, so the machine has no field to save it in.
    Untyped(String),
    /// Its name is bound more than once, so a read of it could be of either binding.
    Ambiguous(String),
}

pub(in crate::body) struct Lifted {
    pub(in crate::body) fields: Vec<Declaration>,
    pub(in crate::body) functions: Vec<Function>,
    pub(in crate::body) lifted: BTreeSet<String>,
    pub(in crate::body) placed: BTreeSet<String>,
}

/// The machine's `functions`, each local of the body that one of them binds and another reads
/// saved as a field, with `inputs`, what the machine is made with, and `provided`, what it sets
/// itself, saved wherever the body reads them.
pub(in crate::body) fn body(
    mut functions: Vec<Function>,
    inputs: &[Param],
    provided: &[Param],
) -> Result<Lifted, Unsaved> {
    let mut extracted = Vec::new();
    for function in &mut functions {
        if let Some(statements) = &mut function.body {
            extract(statements, &mut extracted);
        }
    }
    while !extracted.is_empty() {
        let mut more = Vec::new();
        for function in &mut extracted {
            if let Some(statements) = &mut function.body {
                extract(statements, &mut more);
            }
        }
        functions.append(&mut extracted);
        extracted = more;
    }

    let mut declared = BTreeMap::new();
    let mut binders = BTreeMap::new();
    for input in inputs.iter().chain(provided) {
        declared.insert(input.name.clone(), (usize::MAX, Some(input.ty.clone())));
        binders.insert(input.name.clone(), 1_usize);
    }
    // What each method binds itself, whose reads of those names are of its own bindings.
    let mut own: Vec<BTreeMap<String, usize>> = Vec::new();
    for function in &functions {
        let mut bound = BTreeMap::new();
        binders::count_function(function, &mut bound);
        for (name, count) in &bound {
            let total = binders.entry(name.clone()).or_default();
            *total = total.saturating_add(*count);
        }
        own.push(bound);
    }
    for (owner, function) in functions.iter().enumerate() {
        declarations(
            function.body.as_deref().unwrap_or_default(),
            owner,
            &mut declared,
        );
    }
    let mut used: BTreeMap<String, BTreeSet<usize>> = BTreeMap::new();
    for (owner, function) in functions.iter().enumerate() {
        uses(
            function.body.as_deref().unwrap_or_default(),
            owner,
            &mut used,
        );
    }
    let lifted: BTreeSet<String> = declared
        .iter()
        .filter(|(name, (owner, _))| {
            used.get(*name).is_some_and(|users| {
                users.iter().any(|user| {
                    user != owner
                        && own
                            .get(*user)
                            .is_none_or(|bound| !bound.contains_key(*name))
                })
            })
        })
        .map(|(name, _)| name.clone())
        .collect();
    if let Some(name) = lifted
        .iter()
        .find(|name| binders.get(*name).is_some_and(|count| *count > 1))
    {
        return Err(Unsaved::Ambiguous(name.clone()));
    }
    let placed: BTreeSet<String> = functions
        .iter()
        .flat_map(|function| closed_names(function.body.as_deref().unwrap_or_default()))
        .filter(|name| lifted.contains(name))
        .collect();
    let mut fields = Vec::new();
    for name in &lifted {
        let Some((_, Some(ty))) = declared.get(name) else {
            return Err(Unsaved::Untyped(name.clone()));
        };
        let saved = if placed.contains(name) {
            Runtime::Place.ty(vec![ty.clone()])
        } else {
            ty.clone()
        };
        fields.push(Declaration::Stored {
            name: name.clone(),
            ty: optional(saved),
        });
    }
    for function in &mut functions {
        if let Some(statements) = function.body.take() {
            function.body = Some(rewrite_statements(statements, &lifted, &placed));
        }
    }
    Ok(Lifted {
        fields,
        functions,
        lifted,
        placed,
    })
}

fn optional(ty: Type) -> Type {
    Type::Named {
        path: vec!["Swift".to_owned(), "Optional".to_owned()],
        arguments: vec![ty],
    }
}

fn extract(statements: &mut Vec<Statement>, functions: &mut Vec<Function>) {
    let mut kept = Vec::new();
    for mut statement in std::mem::take(statements) {
        match &mut statement {
            Statement::Local(function) => {
                functions.push(function.clone());
                continue;
            }
            Statement::If {
                then, otherwise, ..
            } => {
                extract(then, functions);
                if let Some(otherwise) = otherwise {
                    extract(otherwise, functions);
                }
            }
            Statement::Switch { cases, default, .. } => {
                for (_, body) in cases {
                    extract(body, functions);
                }
                extract(default, functions);
            }
            Statement::IfAvailable {
                then, otherwise, ..
            } => {
                extract(then, functions);
                extract(otherwise, functions);
            }
            Statement::Loop { body, .. }
            | Statement::ForIn { body, .. }
            | Statement::WhileLet { body, .. }
            | Statement::IfCase { then: body, .. }
            | Statement::Defer(body) => extract(body, functions),
            Statement::Do { body, catch, .. } => {
                extract(body, functions);
                if let Some(catch) = catch {
                    extract(&mut catch.body, functions);
                }
            }
            Statement::Let { .. }
            | Statement::Var { .. }
            | Statement::Expression(_)
            | Statement::Assign { .. }
            | Statement::Return(_)
            | Statement::Throw(_)
            | Statement::Break(_)
            | Statement::Continue(_)
            | Statement::Suspend { .. } => {}
        }
        kept.push(statement);
    }
    *statements = kept;
}

pub(super) fn rewrite_statements(
    statements: Vec<Statement>,
    lifted: &BTreeSet<String>,
    placed: &BTreeSet<String>,
) -> Vec<Statement> {
    statements
        .into_iter()
        .filter_map(|statement| rewrite_statement(statement, lifted, placed))
        .collect()
}

fn rewrite_statement(
    statement: Statement,
    lifted: &BTreeSet<String>,
    placed: &BTreeSet<String>,
) -> Option<Statement> {
    let read = |value| rewrite_expression(value, lifted, placed, Use::Read);
    match statement {
        Statement::Let { name, value, .. } | Statement::Var { name, value, .. }
            if lifted.contains(&name) =>
        {
            value.map(|value| Statement::Assign {
                target: field(&name),
                value: if placed.contains(&name) {
                    Expression::TypeName(Runtime::Place.ty(Vec::new())).call(vec![read(value)])
                } else {
                    read(value)
                },
            })
        }
        Statement::Let { name, ty, value } => Some(Statement::Let {
            name,
            ty,
            value: value.map(read),
        }),
        Statement::Var { name, ty, value } => Some(Statement::Var {
            name,
            ty,
            value: value.map(read),
        }),
        Statement::Expression(value) => Some(Statement::Expression(read(value))),
        Statement::Assign { target, value } => Some(Statement::Assign {
            target: rewrite_expression(target, lifted, placed, Use::Target),
            value: read(value),
        }),
        Statement::Return(value) => Some(Statement::Return(value.map(read))),
        Statement::Throw(value) => Some(Statement::Throw(read(value))),
        Statement::If {
            condition,
            then,
            otherwise,
        } => Some(Statement::If {
            condition: read(condition),
            then: rewrite_statements(then, lifted, placed),
            otherwise: otherwise.map(|body| rewrite_statements(body, lifted, placed)),
        }),
        Statement::Switch {
            value,
            cases,
            default,
        } => Some(Statement::Switch {
            value: read(value),
            cases: cases
                .into_iter()
                .map(|(literal, body)| (literal, rewrite_statements(body, lifted, placed)))
                .collect(),
            default: rewrite_statements(default, lifted, placed),
        }),
        Statement::IfAvailable {
            platform,
            version,
            then,
            otherwise,
        } => Some(Statement::IfAvailable {
            platform,
            version,
            then: rewrite_statements(then, lifted, placed),
            otherwise: rewrite_statements(otherwise, lifted, placed),
        }),
        Statement::Loop { label, body } => Some(Statement::Loop {
            label,
            body: rewrite_statements(body, lifted, placed),
        }),
        Statement::ForIn {
            label,
            name,
            ty,
            sequence,
            body,
        } => Some(Statement::ForIn {
            label,
            name,
            ty,
            sequence: read(sequence),
            body: rewrite_statements(body, lifted, placed),
        }),
        Statement::WhileLet {
            label,
            name,
            ty,
            value,
            body,
        } => Some(Statement::WhileLet {
            label,
            name,
            ty,
            value: read(value),
            body: rewrite_statements(body, lifted, placed),
        }),
        Statement::IfCase {
            case,
            bindings,
            value,
            then,
        } => Some(Statement::IfCase {
            case,
            bindings,
            value: read(value),
            then: rewrite_statements(then, lifted, placed),
        }),
        Statement::Do { label, body, catch } => Some(Statement::Do {
            label,
            body: rewrite_statements(body, lifted, placed),
            catch: catch.map(|Catch { name, thrown, body }| Catch {
                name,
                thrown,
                body: rewrite_statements(body, lifted, placed),
            }),
        }),
        Statement::Defer(body) => Some(Statement::Defer(rewrite_statements(body, lifted, placed))),
        statement @ (Statement::Break(_)
        | Statement::Continue(_)
        | Statement::Local(_)
        | Statement::Suspend { .. }) => Some(statement),
    }
}

pub(super) fn field(name: &str) -> Expression {
    Expression::SelfValue.member(name)
}
