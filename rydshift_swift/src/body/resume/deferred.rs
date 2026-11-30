//! The variables of an async body the lowering declares before it gives them a value. A step
//! after a suspension is a closure, and a construct's way out a local function, both of which
//! capture the variables they read where they are made, which Swift refuses of one not yet given
//! a value. Each is an optional that holds nothing until its value is given, which every read of
//! it unwraps: no read comes before the value, as no Rust code reads a variable before it is
//! given one.

use std::collections::BTreeSet;

use crate::swift::{Argument, Catch, Expression, Literal, Statement, Type};

/// `statements` with each variable declared without a value an optional that holds nothing, each
/// read of one unwrapped.
pub(super) fn initialized(statements: Vec<Statement>) -> Vec<Statement> {
    let mut names = BTreeSet::new();
    deferred_in(&statements, &mut names);
    if names.is_empty() {
        return statements;
    }
    statements
        .into_iter()
        .map(|statement| statement_of(statement, &names))
        .collect()
}

/// The names of the variables `statements` declare without a value, in them and in what they
/// hold, but not in a closure, whose variables are its own.
fn deferred_in(statements: &[Statement], names: &mut BTreeSet<String>) {
    for statement in statements {
        match statement {
            Statement::Let {
                name, value: None, ..
            }
            | Statement::Var {
                name, value: None, ..
            } => {
                names.insert(name.clone());
            }
            Statement::If {
                then, otherwise, ..
            } => {
                deferred_in(then, names);
                deferred_in(otherwise.as_deref().unwrap_or_default(), names);
            }
            Statement::Switch { cases, default, .. } => {
                for (_, body) in cases {
                    deferred_in(body, names);
                }
                deferred_in(default, names);
            }
            Statement::IfAvailable {
                then, otherwise, ..
            } => {
                deferred_in(then, names);
                deferred_in(otherwise, names);
            }
            Statement::Loop { body, .. }
            | Statement::ForIn { body, .. }
            | Statement::WhileLet { body, .. }
            | Statement::IfCase { then: body, .. } => deferred_in(body, names),
            Statement::Do { body, catch, .. } => {
                deferred_in(body, names);
                if let Some(catch) = catch {
                    deferred_in(&catch.body, names);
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
            | Statement::Local(_)
            | Statement::Defer(_)
            | Statement::Suspend { .. } => {}
        }
    }
}

fn statements_of(statements: Vec<Statement>, names: &BTreeSet<String>) -> Vec<Statement> {
    statements
        .into_iter()
        .map(|statement| statement_of(statement, names))
        .collect()
}

fn statement_of(statement: Statement, names: &BTreeSet<String>) -> Statement {
    let read = |expression: Expression| read_of(expression, names);
    match statement {
        Statement::Let {
            name,
            ty: Some(ty),
            value: None,
        }
        | Statement::Var {
            name,
            ty: Some(ty),
            value: None,
        } if names.contains(&name) => Statement::Var {
            name,
            ty: Some(Type::Named {
                path: vec!["Swift".to_owned(), "Optional".to_owned()],
                arguments: vec![ty],
            }),
            value: Some(Expression::Literal(Literal::Nil)),
        },
        Statement::Let { name, ty, value } => Statement::Let {
            name,
            ty,
            value: value.map(read),
        },
        Statement::Var { name, ty, value } => Statement::Var {
            name,
            ty,
            value: value.map(read),
        },
        Statement::Expression(value) => Statement::Expression(read(value)),
        // A variable given its value is written whole; a part of one is written through it.
        Statement::Assign { target, value } => Statement::Assign {
            target: match target {
                Expression::Name(name) => Expression::Name(name),
                target => read(target),
            },
            value: read(value),
        },
        Statement::Return(value) => Statement::Return(value.map(read)),
        Statement::Throw(value) => Statement::Throw(read(value)),
        Statement::If {
            condition,
            then,
            otherwise,
        } => Statement::If {
            condition: read(condition),
            then: statements_of(then, names),
            otherwise: otherwise.map(|otherwise| statements_of(otherwise, names)),
        },
        Statement::Switch {
            value,
            cases,
            default,
        } => Statement::Switch {
            value: read(value),
            cases: cases
                .into_iter()
                .map(|(literal, body)| (literal, statements_of(body, names)))
                .collect(),
            default: statements_of(default, names),
        },
        Statement::IfAvailable {
            platform,
            version,
            then,
            otherwise,
        } => Statement::IfAvailable {
            platform,
            version,
            then: statements_of(then, names),
            otherwise: statements_of(otherwise, names),
        },
        Statement::Loop { label, body } => Statement::Loop {
            label,
            body: statements_of(body, names),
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
            sequence: read(sequence),
            body: statements_of(body, names),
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
            value: read(value),
            body: statements_of(body, names),
        },
        Statement::IfCase {
            case,
            bindings,
            value,
            then,
        } => Statement::IfCase {
            case,
            bindings,
            value: read(value),
            then: statements_of(then, names),
        },
        Statement::Do { label, body, catch } => Statement::Do {
            label,
            body: statements_of(body, names),
            catch: catch.map(|Catch { name, thrown, body }| Catch {
                name,
                thrown,
                body: statements_of(body, names),
            }),
        },
        statement @ (Statement::Break(_)
        | Statement::Continue(_)
        | Statement::Local(_)
        | Statement::Defer(_)
        | Statement::Suspend { .. }) => statement,
    }
}

/// `expression` with each read of a variable of `names` unwrapped.
fn read_of(expression: Expression, names: &BTreeSet<String>) -> Expression {
    let read = |expression: Expression| read_of(expression, names);
    let boxed = |expression: Box<Expression>| Box::new(read_of(*expression, names));
    let arguments = |arguments: Vec<Argument>| {
        arguments
            .into_iter()
            .map(|Argument { label, value }| Argument {
                label,
                value: read_of(value, names),
            })
            .collect()
    };
    match expression {
        Expression::Name(name) if names.contains(&name) => {
            Expression::Forced(Box::new(Expression::Name(name)))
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
        Expression::Tuple(parts) => Expression::Tuple(parts.into_iter().map(read).collect()),
        Expression::Array(parts) => Expression::Array(parts.into_iter().map(read).collect()),
        Expression::Forced(value) => Expression::Forced(boxed(value)),
        Expression::InOut(place) => Expression::InOut(boxed(place)),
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
            body: statements_of(body, names),
        },
        Expression::Asynchronous {
            throws,
            output,
            body,
        } => Expression::Asynchronous {
            throws,
            output,
            body: statements_of(body, names),
        },
        expression @ (Expression::Name(_)
        | Expression::Literal(_)
        | Expression::TypeName(_)
        | Expression::Implicit(_)
        | Expression::SelfValue
        | Expression::SuperInit
        | Expression::Metatype(_)
        | Expression::Typed { .. }) => expression,
    }
}
