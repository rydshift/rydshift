//! A closure that throws, written straight to a place, held in a constant first: Swift's compiler
//! crashes on one written to a property of a generic type, as `MutRef`'s `value` is, where it
//! captures a value of a class generic over a type pack, as the runtime's `Owning` is. So is a
//! closure handed straight to a `call`, as `Owning`'s, whose parameter is an element of a type
//! pack: one the compiler writes at the pack's form rather than its own crashes its IR generation.

use super::bodies::{rewrite_bodies, rewrite_declaration_bodies};
use super::{Expression, File, Statement};

/// `file` with each closure that throws, assigned to a place, and each handed straight to a
/// `call`, held in a constant first.
pub fn holding_closures(mut file: File) -> File {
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
        let mut statement = called_closures_held(statement, &mut rewritten, count);
        statement = match statement {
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

/// `statement` with each closure it hands straight to a `call`, outside the closures it holds,
/// held in a constant pushed to `rewritten` before it. Making a closure runs nothing, so making
/// it before the call's other arguments are read changes nothing.
fn called_closures_held(
    mut statement: Statement,
    rewritten: &mut Vec<Statement>,
    count: &mut usize,
) -> Statement {
    match &mut statement {
        Statement::Let {
            value: Some(value), ..
        }
        | Statement::Var {
            value: Some(value), ..
        }
        | Statement::Expression(value)
        | Statement::Throw(value)
        | Statement::Return(Some(value))
        | Statement::If {
            condition: value, ..
        }
        | Statement::Switch { value, .. }
        | Statement::ForIn {
            sequence: value, ..
        } => called_in(value, rewritten, count),
        Statement::Assign { target, value } => {
            called_in(target, rewritten, count);
            called_in(value, rewritten, count);
        }
        Statement::Let { value: None, .. }
        | Statement::Var { value: None, .. }
        | Statement::Return(None)
        | Statement::WhileLet { .. }
        | Statement::IfCase { .. }
        | Statement::IfAvailable { .. }
        | Statement::Loop { .. }
        | Statement::Defer(_)
        | Statement::Do { .. }
        | Statement::Local(_)
        | Statement::Break(_)
        | Statement::Continue(_)
        | Statement::Suspend { .. } => {}
    }
    statement
}

fn called_in(expression: &mut Expression, rewritten: &mut Vec<Statement>, count: &mut usize) {
    match expression {
        // A closure's body is code of its own, which `held` rewrites.
        Expression::Closure { .. } | Expression::Asynchronous { .. } => {}
        Expression::Call { callee, arguments } => {
            called_in(callee, rewritten, count);
            let calls = matches!(callee.as_ref(), Expression::Member(_, name) if name == "call");
            for argument in arguments {
                if calls && matches!(argument.value, Expression::Closure { .. }) {
                    let name = format!("called_closure_{count}");
                    *count = count.saturating_add(1);
                    let closure =
                        std::mem::replace(&mut argument.value, Expression::Name(name.clone()));
                    rewritten.push(Statement::Let {
                        name,
                        ty: None,
                        value: Some(closure),
                    });
                } else {
                    called_in(&mut argument.value, rewritten, count);
                }
            }
        }
        Expression::Indexed { base, arguments } => {
            called_in(base, rewritten, count);
            for argument in arguments {
                called_in(&mut argument.value, rewritten, count);
            }
        }
        Expression::Try { value: base, .. }
        | Expression::Member(base, _)
        | Expression::Await(base)
        | Expression::Forced(base)
        | Expression::InOut(base)
        | Expression::Whole(base)
        | Expression::Cast { value: base, .. }
        | Expression::Prefix { operand: base, .. } => called_in(base, rewritten, count),
        Expression::Binary { lhs, rhs, .. }
        | Expression::Subscript {
            base: lhs,
            index: rhs,
        } => {
            called_in(lhs, rewritten, count);
            called_in(rhs, rewritten, count);
        }
        Expression::Tuple(parts) | Expression::Array(parts) => {
            for part in parts {
                called_in(part, rewritten, count);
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
