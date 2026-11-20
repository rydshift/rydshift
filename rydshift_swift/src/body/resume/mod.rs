//! An async body as Swift steps it. The body lowers to statements as any body does, with a
//! `Suspend` where it yields; each is split off into a private method the next poll runs, selected
//! by the generated `Future` subclass's numeric state. A local live across methods is a stored
//! optional field. What follows a construct that holds a suspension is a private method each of
//! its ways out calls; a loop that holds one runs its iterations without
//! recursing; a `do` that holds one runs its body and its catch as functions, which every step
//! inside it enters again, so a panic there unwinds through the scopes it would have. The body's
//! locals are the machine's fields, read and written where they are.

mod deferred;
mod frames;
mod jumps;
pub(super) mod lifted;

use std::cell::{Cell, RefCell};

use rydshift_ir::symbol::SpanId;

use super::Lowering;
use super::suspend::poll_location;
use crate::runtime::cancellation::cancels;
use crate::runtime::thrown::panics;
use crate::swift::{Catch, Expression, Function, Param, Statement, Thrown, Type};

pub(crate) struct Machine {
    pub(crate) ended: Type,
    pub(crate) span: SpanId,
    pub(crate) caller: Option<String>,
    pub(crate) state_name: String,
    /// The machine's field of the resumption of the poll that runs the step, which `step` sets.
    pub(crate) resumed: String,
    state: Cell<u32>,
    steps: RefCell<Vec<Function>>,
}

impl Machine {
    pub(crate) fn new(
        ended: Type,
        span: SpanId,
        caller: Option<String>,
        state_name: String,
        resumed: String,
    ) -> Self {
        Machine {
            ended,
            span,
            caller,
            state_name,
            resumed,
            state: Cell::new(0),
            steps: RefCell::new(Vec::new()),
        }
    }

    fn add_step(&self, body: Vec<Statement>) -> u32 {
        let state = self.state.get().saturating_add(1);
        self.state.set(state);
        self.steps.borrow_mut().push(Function {
            name: format!("resume_{state}"),
            is_static: false,
            generics: Vec::new(),
            params: Vec::new(),
            throws: Some(cancels()),
            output: self.ended.clone(),
            requirements: Vec::new(),
            body: Some(body),
        });
        state
    }

    pub(crate) fn take_steps(&self) -> Vec<Function> {
        self.steps.take()
    }
}

#[derive(Clone)]
enum Tail {
    Call(String),
    Fell,
    Again,
}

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

/// A local function of no parameters that gives what a step ends as.
fn local(name: &str, params: Vec<Param>, machine: &Machine, body: Vec<Statement>) -> Statement {
    Statement::Local(Function {
        name: name.to_owned(),
        is_static: false,
        generics: Vec::new(),
        params,
        throws: Some(panics()),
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
                    value: Expression::name(&machine.resumed)
                        .member("polled")
                        .call(Vec::new())
                        .tried_as(Thrown::Cancellation),
                }];
                if let Some(caller) = &machine.caller {
                    resumed.push(Statement::Assign {
                        target: Expression::name(caller),
                        value: poll_location(&machine.resumed),
                    });
                }
                resumed.extend(self.resumable(rest, machine, tail, frames)?);
                let body = self.entered(resumed, frames, machine);
                let state = machine.add_step(body);
                out.push(Statement::Assign {
                    target: Expression::SelfValue.member(&machine.state_name),
                    value: Expression::Typed {
                        literal: crate::swift::Literal::Integer {
                            magnitude: u128::from(state),
                            negative: false,
                        },
                        ty: Type::named("Swift", &["UInt32"]),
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
                            escaping: true,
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
            | Statement::Switch { .. }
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
