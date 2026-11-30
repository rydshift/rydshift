//! The code of a program that aborts on a panic: what it runs throws no panic.

use super::super::throws::may_throw;
use super::super::{Argument, Catch, Expression, Literal, Statement, Thrown};
use super::types::{resumption, ty};
use super::unread::unread;
use super::{Thrower, function, unpanicked};

pub(super) fn statements(written: Vec<Statement>, thrower: Thrower) -> Vec<Statement> {
    written
        .into_iter()
        .map(|written| statement(written, thrower))
        .collect()
}

fn statement(written: Statement, thrower: Thrower) -> Statement {
    match written {
        Statement::Let {
            name,
            ty: declared,
            value,
        } => Statement::Let {
            name,
            ty: declared.map(ty),
            value: value.map(expression),
        },
        Statement::Var {
            name,
            ty: declared,
            value,
        } => Statement::Var {
            name,
            ty: declared.map(ty),
            value: value.map(expression),
        },
        Statement::Expression(value) => Statement::Expression(expression(value)),
        Statement::Assign { target, value } => Statement::Assign {
            target: expression(target),
            value: expression(value),
        },
        Statement::Return(value) => Statement::Return(value.map(expression)),
        Statement::Throw(value) => match thrower {
            Thrower::Throws => Statement::Throw(expression(value)),
            Thrower::Nothing => Statement::Expression(
                Expression::path("Swift", &["fatalError"]).call(vec![Expression::Literal(
                    Literal::String(
                        "rydshift: a panic that unwinds, in a program that aborts on one"
                            .to_owned(),
                    ),
                )]),
            ),
        },
        Statement::If {
            condition,
            then,
            otherwise,
        } => Statement::If {
            condition: expression(condition),
            then: statements(then, thrower),
            otherwise: otherwise.map(|otherwise| statements(otherwise, thrower)),
        },
        Statement::Switch {
            value,
            cases,
            default,
        } => Statement::Switch {
            value: expression(value),
            cases: cases
                .into_iter()
                .map(|(literal, body)| (literal, statements(body, thrower)))
                .collect(),
            default: statements(default, thrower),
        },
        Statement::Loop { label, body } => Statement::Loop {
            label,
            body: unread(statements(body, thrower)),
        },
        Statement::ForIn {
            label,
            name,
            ty: element,
            sequence,
            body,
        } => Statement::ForIn {
            label,
            name,
            ty: ty(element),
            sequence: expression(sequence),
            body: unread(statements(body, thrower)),
        },
        Statement::WhileLet {
            label,
            name,
            ty: element,
            value,
            body,
        } => Statement::WhileLet {
            label,
            name,
            ty: ty(element),
            value: expression(value),
            body: unread(statements(body, thrower)),
        },
        Statement::Break(label) => Statement::Break(label),
        Statement::Continue(label) => Statement::Continue(label),
        Statement::IfCase {
            case,
            bindings,
            value,
            then,
        } => Statement::IfCase {
            case,
            bindings,
            value: expression(value),
            then: statements(then, thrower),
        },
        Statement::IfAvailable {
            platform,
            version,
            then,
            otherwise,
        } => Statement::IfAvailable {
            platform,
            version,
            then: statements(then, thrower),
            otherwise: statements(otherwise, thrower),
        },
        Statement::Do { label, body, catch } => {
            let inner = match catch {
                Some(_) => Thrower::Throws,
                None => thrower,
            };
            let body = statements(body, inner);
            // A `catch` of what can no longer throw is one Swift warns can never run.
            let catch = catch.filter(|_| may_throw(&body)).map(|caught| Catch {
                name: caught.name,
                thrown: caught.thrown,
                body: statements(caught.body, thrower),
            });
            Statement::Do { label, body, catch }
        }
        Statement::Local(declared) => Statement::Local(function(declared)),
        Statement::Defer(body) => Statement::Defer(statements(body, Thrower::Nothing)),
        Statement::Suspend { into } => Statement::Suspend { into },
    }
}

fn arguments(given: Vec<Argument>) -> Vec<Argument> {
    given
        .into_iter()
        .map(|argument| Argument {
            label: argument.label,
            value: expression(argument.value),
        })
        .collect()
}

fn boxed(value: Expression) -> Box<Expression> {
    Box::new(expression(value))
}

pub(super) fn expression(written: Expression) -> Expression {
    match written {
        Expression::Try {
            thrown: Thrown::Panic,
            value,
        } => expression(*value),
        Expression::Try { thrown, value } => Expression::Try {
            thrown,
            value: boxed(*value),
        },
        Expression::Closure {
            params: taken,
            throws,
            output,
            body,
        } => {
            let resumes = taken.iter().any(|(_, param)| resumption(param));
            let throws = if resumes { throws } else { unpanicked(throws) };
            let thrower = Thrower::of(throws.as_ref());
            Expression::Closure {
                params: taken
                    .into_iter()
                    .map(|(name, param)| (name, ty(param)))
                    .collect(),
                throws,
                output: ty(output),
                body: unread(statements(body, thrower)),
            }
        }
        Expression::Asynchronous {
            throws,
            output,
            body,
        } => {
            let throws = unpanicked(throws);
            let thrower = Thrower::of(throws.as_ref());
            Expression::Asynchronous {
                throws,
                output: ty(output),
                body: unread(statements(body, thrower)),
            }
        }
        Expression::Member(base, name) => Expression::Member(boxed(*base), name),
        Expression::Call {
            callee,
            arguments: given,
        } => Expression::Call {
            callee: boxed(*callee),
            arguments: arguments(given),
        },
        Expression::Await(value) => Expression::Await(boxed(*value)),
        Expression::Binary { operator, lhs, rhs } => Expression::Binary {
            operator,
            lhs: boxed(*lhs),
            rhs: boxed(*rhs),
        },
        Expression::Prefix { operator, operand } => Expression::Prefix {
            operator,
            operand: boxed(*operand),
        },
        Expression::Tuple(parts) => Expression::Tuple(parts.into_iter().map(expression).collect()),
        Expression::Array(elements) => {
            Expression::Array(elements.into_iter().map(expression).collect())
        }
        Expression::TypeName(named) => Expression::TypeName(ty(named)),
        Expression::Forced(value) => Expression::Forced(boxed(*value)),
        Expression::InOut(place) => Expression::InOut(boxed(*place)),
        Expression::Whole(base) => Expression::Whole(boxed(*base)),
        Expression::Subscript { base, index } => Expression::Subscript {
            base: boxed(*base),
            index: boxed(*index),
        },
        Expression::Indexed {
            base,
            arguments: given,
        } => Expression::Indexed {
            base: boxed(*base),
            arguments: arguments(given),
        },
        Expression::Cast {
            value,
            ty: target,
            cast,
        } => Expression::Cast {
            value: boxed(*value),
            ty: ty(target),
            cast,
        },
        Expression::FunctionValue { value, ty: target } => Expression::FunctionValue {
            value: boxed(*value),
            ty: ty(target),
        },
        Expression::Contextual(closure) => Expression::Contextual(boxed(*closure)),
        Expression::Metatype(named) => Expression::Metatype(ty(named)),
        Expression::Typed { literal, ty: read } => Expression::Typed {
            literal,
            ty: ty(read),
        },
        Expression::Name(_)
        | Expression::Literal(_)
        | Expression::Implicit(_)
        | Expression::SelfValue
        | Expression::SuperInit => written,
    }
}
