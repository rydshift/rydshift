//! An async body as Swift steps it. The body lowers to statements as any body does, with a
//! `Suspend` where it yields; each is split off into the step the next poll runs, a closure that
//! goes on with what follows the suspension. What follows a construct that holds a suspension is a
//! local function each of its ways out calls; a loop that holds one runs its iterations without
//! recursing; a `do` that holds one runs its body and its catch as functions, which every step
//! inside it enters again, so a panic there unwinds through the scopes it would have. The body's
//! locals are the closures' captures, read and written where they are.

mod deferred;
mod frames;
mod jumps;

use rydshift_ir::symbol::SpanId;

use super::Lowering;
use super::suspend::poll_location;
use crate::runtime::{Runtime, panic_type};
use crate::swift::{Catch, Expression, Function, Param, Statement, Type};

/// What an async body's steps are typed by: the variable that holds the next step, and what a
/// step ends as (`StepEnd<T>`).
pub(crate) struct Machine {
    pub(crate) step: String,
    pub(crate) ended: Type,
    /// The body's, where what cannot be split is reported.
    pub(crate) span: SpanId,
    /// The variable a `#[track_caller]` body reads its caller's location from, which each
    /// resumption sets to the location its poll was handed.
    pub(crate) caller: Option<String>,
}

/// What ends a part of the body that runs to its end.
#[derive(Clone)]
enum Tail {
    /// What follows it, a local function.
    Call(String),
    /// The end of a `do`'s body, which what follows the `do` goes on from.
    Fell,
    /// The end of an iteration of a loop, which runs the loop again.
    Again,
}

/// A construct that holds a suspension, which the step after the suspension enters again.
#[derive(Clone)]
enum Frame {
    /// A loop: `run` runs its iterations, and `after` follows it.
    Loop {
        label: Option<String>,
        run: String,
        after: Tail,
    },
    /// A `do`: the function its catch is, where it has one, and what follows it.
    Handler {
        label: Option<String>,
        caught: Option<String>,
        after: String,
    },
}

/// Whether any of `statements` suspends.
pub(crate) fn suspends_in(statements: &[Statement]) -> bool {
    statements.iter().any(suspends)
}

/// Whether `statement` suspends, or holds a statement that does.
fn suspends(statement: &Statement) -> bool {
    let any = |statements: &[Statement]| statements.iter().any(suspends);
    match statement {
        Statement::Suspend { .. } => true,
        Statement::If {
            then, otherwise, ..
        } => any(then) || otherwise.as_deref().is_some_and(any),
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
fn leaves(statements: &[Statement]) -> bool {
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

/// A local function of no parameters that gives what a step ends as.
fn local(name: &str, params: Vec<Param>, machine: &Machine, body: Vec<Statement>) -> Statement {
    Statement::Local(Function {
        name: name.to_owned(),
        is_static: false,
        generics: Vec::new(),
        params,
        throws: Some(panic_type()),
        output: machine.ended.clone(),
        requirements: Vec::new(),
        body: Some(body),
    })
}

/// `try name()`.
fn called(name: &str) -> Expression {
    Expression::name(name).call(Vec::new()).tried()
}

/// `StepEnd<T>.case`, of `value` where it holds one.
fn end(machine: &Machine, case: &str, value: Option<Expression>) -> Expression {
    let member = Expression::TypeName(machine.ended.clone()).member(case);
    match value {
        Some(value) => member.call(vec![value]),
        None => member,
    }
}

/// What ends a part by `tail`.
fn ended_by(tail: &Tail, machine: &Machine) -> Statement {
    Statement::Return(Some(match tail {
        Tail::Call(name) => called(name),
        Tail::Fell => end(machine, "fell", None),
        Tail::Again => end(machine, "again", None),
    }))
}

/// A `for` or `while let` loop as a loop of its own that takes each value, `next`'s, until there
/// is none: a loop whose iterator is a variable of the body's, which a step holds as it suspends.
fn unrolled(
    label: Option<String>,
    name: String,
    ty: Type,
    next: Expression,
    held: String,
    mut body: Vec<Statement>,
) -> Statement {
    let mut iteration = vec![
        Statement::Let {
            name: held.clone(),
            ty: Some(Type::Named {
                path: vec!["Swift".to_owned(), "Optional".to_owned()],
                arguments: vec![ty.clone()],
            }),
            value: Some(next),
        },
        Statement::IfCase {
            case: "none".to_owned(),
            bindings: Vec::new(),
            value: Expression::name(&held),
            then: vec![Statement::Break(None)],
        },
        Statement::Let {
            name,
            ty: Some(ty),
            value: Some(Expression::Forced(Box::new(Expression::name(&held)))),
        },
    ];
    iteration.append(&mut body);
    Statement::Loop {
        label,
        body: iteration,
    }
}

impl Lowering<'_, '_> {
    /// `statements`, an async body, as the first of its steps.
    pub(crate) fn resumable_body(
        &mut self,
        statements: Vec<Statement>,
        machine: &Machine,
    ) -> Option<Vec<Statement>> {
        self.resumable(deferred::initialized(statements), machine, &Tail::Fell, &[])
    }

    /// `statements` as what runs them until they suspend or end, ending as `tail` says where
    /// they end normally, inside `frames`.
    fn resumable(
        &mut self,
        statements: Vec<Statement>,
        machine: &Machine,
        tail: &Tail,
        frames: &[Frame],
    ) -> Option<Vec<Statement>> {
        let mut out = Vec::new();
        let mut remaining = statements.into_iter();
        while let Some(statement) = remaining.next() {
            if !suspends(&statement) {
                out.push(self.settled_jumps(statement, machine, frames, &mut Vec::new()));
                continue;
            }
            let rest: Vec<Statement> = remaining.collect();
            self.split(statement, rest, machine, tail, frames, &mut out)?;
            return Some(out);
        }
        if !leaves(&out) {
            out.push(ended_by(tail, machine));
        }
        Some(out)
    }

    /// `statement`, which holds a suspension, followed by `rest`.
    fn split(
        &mut self,
        statement: Statement,
        rest: Vec<Statement>,
        machine: &Machine,
        tail: &Tail,
        frames: &[Frame],
        out: &mut Vec<Statement>,
    ) -> Option<()> {
        match statement {
            Statement::Suspend { into } => {
                let mut resumed = vec![Statement::Assign {
                    target: Expression::name(&into),
                    value: Expression::name("resumed")
                        .member("polled")
                        .call(Vec::new())
                        .tried(),
                }];
                if let Some(caller) = &machine.caller {
                    resumed.push(Statement::Assign {
                        target: Expression::name(caller),
                        value: poll_location(),
                    });
                }
                resumed.extend(self.resumable(rest, machine, tail, frames)?);
                let body = self.entered(resumed, frames, machine);
                out.push(Statement::Assign {
                    target: Expression::name(&machine.step),
                    value: Expression::Closure {
                        params: vec![("resumed".to_owned(), Runtime::Resumption.ty(Vec::new()))],
                        throws: Some(panic_type()),
                        output: machine.ended.clone(),
                        body,
                    },
                });
                out.push(Statement::Return(Some(end(machine, "pending", None))));
            }
            Statement::If {
                condition,
                then,
                otherwise,
            } => {
                let after = self.after(rest, machine, tail, frames, out)?;
                let then = self.resumable(then, machine, &after, frames)?;
                let otherwise =
                    self.resumable(otherwise.unwrap_or_default(), machine, &after, frames)?;
                out.push(Statement::If {
                    condition,
                    then,
                    otherwise: Some(otherwise),
                });
            }
            Statement::IfAvailable {
                platform,
                version,
                then,
                otherwise,
            } => {
                let after = self.after(rest, machine, tail, frames, out)?;
                let then = self.resumable(then, machine, &after, frames)?;
                let otherwise = self.resumable(otherwise, machine, &after, frames)?;
                out.push(Statement::IfAvailable {
                    platform,
                    version,
                    then,
                    otherwise,
                });
            }
            Statement::IfCase {
                case,
                bindings,
                value,
                then,
            } => {
                let after = self.after(rest, machine, tail, frames, out)?;
                let then = self.resumable(then, machine, &after, frames)?;
                out.push(Statement::IfCase {
                    case,
                    bindings,
                    value,
                    then,
                });
                out.push(ended_by(&after, machine));
            }
            Statement::Loop { label, body } => {
                let after = self.after(rest, machine, tail, frames, out)?;
                self.looped(label, body, after, machine, frames, out)?;
            }
            Statement::ForIn {
                label,
                name,
                ty,
                sequence,
                body,
            } => {
                let iterator = self.fresh("iterator");
                out.push(Statement::Var {
                    name: iterator.clone(),
                    ty: None,
                    value: Some(sequence.member("makeIterator").call(Vec::new())),
                });
                let next = Expression::name(&iterator).member("next").call(Vec::new());
                let held = self.fresh("next");
                let unrolled = unrolled(label, name, ty, next, held, body);
                self.split(unrolled, rest, machine, tail, frames, out)?;
            }
            Statement::WhileLet {
                label,
                name,
                ty,
                value,
                body,
            } => {
                let held = self.fresh("next");
                let unrolled = unrolled(label, name, ty, value, held, body);
                self.split(unrolled, rest, machine, tail, frames, out)?;
            }
            Statement::Do { label, body, catch } => {
                let after = self.after_function(rest, machine, tail, frames, out)?;
                let caught = match catch {
                    Some(Catch { name, thrown, body }) => {
                        let function = self.fresh("caught");
                        // What the catch runs is outside the `do`.
                        let handled = self.resumable(body, machine, &Tail::Fell, frames)?;
                        let param = Param {
                            label: None,
                            name,
                            ty: thrown,
                            inout: false,
                        };
                        out.push(local(&function, vec![param], machine, handled));
                        Some(function)
                    }
                    None => None,
                };
                let frame = Frame::Handler {
                    label,
                    caught,
                    after,
                };
                let inner: Vec<Frame> = frames.iter().cloned().chain([frame.clone()]).collect();
                let part = self.fresh("part");
                let ran = self.resumable(body, machine, &Tail::Fell, &inner)?;
                out.push(local(&part, Vec::new(), machine, ran));
                out.extend(self.handled(&part, &frame, machine));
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
            | Statement::Defer(_) => {
                self.module.error(
                    machine.span,
                    "rydshift: a statement of an async body suspends that holds no suspension",
                );
                return None;
            }
        }
        Some(())
    }

    /// What follows a construct, `rest`, then `tail`: a local function where there is anything
    /// before the tail, which each way out of the construct calls.
    fn after(
        &mut self,
        rest: Vec<Statement>,
        machine: &Machine,
        tail: &Tail,
        frames: &[Frame],
        out: &mut Vec<Statement>,
    ) -> Option<Tail> {
        if rest.is_empty() {
            return Some(tail.clone());
        }
        Some(Tail::Call(
            self.after_function(rest, machine, tail, frames, out)?,
        ))
    }

    /// What follows a construct as a local function, which a step entering the construct again
    /// names.
    fn after_function(
        &mut self,
        rest: Vec<Statement>,
        machine: &Machine,
        tail: &Tail,
        frames: &[Frame],
        out: &mut Vec<Statement>,
    ) -> Option<String> {
        let name = self.fresh("after");
        let body = self.resumable(rest, machine, tail, frames)?;
        out.push(local(&name, Vec::new(), machine, body));
        Some(name)
    }
}
