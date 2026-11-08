//! A closure that throws, written straight to a place, held in a constant first: Swift's compiler
//! crashes on one written to a property of a generic type, as `MutRef`'s `value` is, where it
//! captures a value of a class generic over a type pack, as the runtime's `Owning` is.

use super::bodies::{rewrite_bodies, rewrite_declaration_bodies};
use super::{Expression, File, Statement};

/// `file` with each closure that throws, assigned to a place, held in a constant first.
pub fn holding_assigned_closures(mut file: File) -> File {
    for declaration in &mut file.declarations {
        rewrite_declaration_bodies(declaration, &mut held);
    }
    file
}

fn held(mut body: Vec<Statement>) -> Vec<Statement> {
    rewrite_bodies(&mut body, &mut held);
    let mut count = 0_usize;
    held_in(body, &mut count)
}

/// `statements`, and those of each block of them, each assignment of a closure that throws split
/// into the constant that holds it and the assignment of that constant.
fn held_in(statements: Vec<Statement>, count: &mut usize) -> Vec<Statement> {
    let mut rewritten = Vec::with_capacity(statements.len());
    for statement in statements {
        let mut statement = match statement {
            Statement::Assign {
                target,
                value:
                    value @ Expression::Closure {
                        throws: Some(_), ..
                    },
            } => {
                let name = format!("assigned_closure_{count}");
                *count = count.saturating_add(1);
                rewritten.push(Statement::Let {
                    name: name.clone(),
                    ty: None,
                    value: Some(value),
                });
                rewritten.push(Statement::Assign {
                    target,
                    value: Expression::Name(name),
                });
                continue;
            }
            other => other,
        };
        match &mut statement {
            Statement::If {
                then, otherwise, ..
            } => {
                *then = held_in(std::mem::take(then), count);
                if let Some(otherwise) = otherwise {
                    *otherwise = held_in(std::mem::take(otherwise), count);
                }
            }
            Statement::Switch { cases, default, .. } => {
                for (_, case) in cases.iter_mut() {
                    *case = held_in(std::mem::take(case), count);
                }
                *default = held_in(std::mem::take(default), count);
            }
            Statement::IfAvailable {
                then, otherwise, ..
            } => {
                *then = held_in(std::mem::take(then), count);
                *otherwise = held_in(std::mem::take(otherwise), count);
            }
            Statement::ForIn { body, .. }
            | Statement::WhileLet { body, .. }
            | Statement::IfCase { then: body, .. }
            | Statement::Loop { body, .. }
            | Statement::Defer(body) => *body = held_in(std::mem::take(body), count),
            Statement::Do { body, catch, .. } => {
                *body = held_in(std::mem::take(body), count);
                if let Some(catch) = catch {
                    catch.body = held_in(std::mem::take(&mut catch.body), count);
                }
            }
            Statement::Let { .. }
            | Statement::Var { .. }
            | Statement::Expression(_)
            | Statement::Throw(_)
            | Statement::Return(_)
            | Statement::Assign { .. }
            | Statement::Local(_)
            | Statement::Break(_)
            | Statement::Continue(_)
            | Statement::Suspend { .. } => {}
        }
        rewritten.push(statement);
    }
    rewritten
}
