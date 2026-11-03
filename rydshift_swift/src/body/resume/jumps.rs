//! The jumps of a part of an async body that holds no suspension: each `return` gives what a
//! step ends as, and each `break` or `continue` that leaves a construct split at a suspension ends
//! the part it is in as that construct's way out.

use super::{Frame, Machine, Tail, end, ended_by};
use crate::body::Lowering;
use crate::swift::{Catch, Expression, Statement};

impl Lowering<'_, '_> {
    /// `statement`, which holds no suspension, with each `return` giving what a step ends as,
    /// and each `break` or `continue` that leaves a construct of `frames` ending the part it is in
    /// as that construct's way out. `kept` are the labels of the loops and `do`s inside the
    /// statement that hold it, `None` for a loop's own.
    pub(super) fn settled_jumps(
        &mut self,
        statement: Statement,
        machine: &Machine,
        frames: &[Frame],
        kept: &mut Vec<Option<String>>,
    ) -> Statement {
        let inner =
            |lowering: &mut Self, statements: Vec<Statement>, kept: &mut Vec<Option<String>>| {
                statements
                    .into_iter()
                    .map(|statement| lowering.settled_jumps(statement, machine, frames, kept))
                    .collect::<Vec<_>>()
            };
        match statement {
            Statement::Return(value) => Statement::Return(Some(end(
                machine,
                "ready",
                Some(value.unwrap_or(Expression::Tuple(Vec::new()))),
            ))),
            Statement::Break(label) => self.jump(label, Jump::Break, machine, frames, kept),
            Statement::Continue(label) => self.jump(label, Jump::Continue, machine, frames, kept),
            Statement::If {
                condition,
                then,
                otherwise,
            } => Statement::If {
                condition,
                then: inner(self, then, kept),
                otherwise: otherwise.map(|otherwise| inner(self, otherwise, kept)),
            },
            Statement::Switch {
                value,
                cases,
                default,
            } => Statement::Switch {
                value,
                cases: cases
                    .into_iter()
                    .map(|(literal, body)| (literal, inner(self, body, kept)))
                    .collect(),
                default: inner(self, default, kept),
            },
            Statement::IfAvailable {
                platform,
                version,
                then,
                otherwise,
            } => Statement::IfAvailable {
                platform,
                version,
                then: inner(self, then, kept),
                otherwise: inner(self, otherwise, kept),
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
                then: inner(self, then, kept),
            },
            Statement::Loop { label, body } => {
                kept.push(None);
                kept.push(label.clone());
                let body = inner(self, body, kept);
                kept.truncate(kept.len().saturating_sub(2));
                Statement::Loop { label, body }
            }
            Statement::ForIn {
                label,
                name,
                ty,
                sequence,
                body,
            } => {
                kept.push(None);
                kept.push(label.clone());
                let body = inner(self, body, kept);
                kept.truncate(kept.len().saturating_sub(2));
                Statement::ForIn {
                    label,
                    name,
                    ty,
                    sequence,
                    body,
                }
            }
            Statement::WhileLet {
                label,
                name,
                ty,
                value,
                body,
            } => {
                kept.push(None);
                kept.push(label.clone());
                let body = inner(self, body, kept);
                kept.truncate(kept.len().saturating_sub(2));
                Statement::WhileLet {
                    label,
                    name,
                    ty,
                    value,
                    body,
                }
            }
            Statement::Do { label, body, catch } => {
                // A `do` is left by a `break` of its label alone.
                let labelled = label.is_some();
                if labelled {
                    kept.push(label.clone());
                }
                let body = inner(self, body, kept);
                if labelled {
                    kept.pop();
                }
                let catch = catch.map(|Catch { name, thrown, body }| Catch {
                    name,
                    thrown,
                    body: inner(self, body, kept),
                });
                Statement::Do { label, body, catch }
            }
            statement @ (Statement::Let { .. }
            | Statement::Var { .. }
            | Statement::Expression(_)
            | Statement::Assign { .. }
            | Statement::Throw(_)
            | Statement::Local(_)
            | Statement::Defer(_)
            | Statement::Suspend { .. }) => statement,
        }
    }

    /// A `break` or `continue` of `label`, or of the loop it is in: as it is where a construct
    /// inside the statement it is in holds it, and otherwise the way out of the construct of
    /// `frames` it leaves.
    fn jump(
        &mut self,
        label: Option<String>,
        jump: Jump,
        machine: &Machine,
        frames: &[Frame],
        kept: &[Option<String>],
    ) -> Statement {
        let stays = match &label {
            None => kept.iter().any(Option::is_none),
            Some(label) => kept.iter().any(|kept| kept.as_deref() == Some(label)),
        };
        let unchanged = || match jump {
            Jump::Break => Statement::Break(label.clone()),
            Jump::Continue => Statement::Continue(label.clone()),
        };
        if stays {
            return unchanged();
        }
        let target = frames.iter().rev().find(|frame| match (frame, &label) {
            (Frame::Loop { .. }, None) => true,
            (Frame::Loop { label: own, .. } | Frame::Handler { label: own, .. }, Some(label)) => {
                own.as_deref() == Some(label)
            }
            (Frame::Handler { .. }, None) => false,
        });
        match (target, jump) {
            (Some(Frame::Loop { after, .. }), Jump::Break) => ended_by(after, machine),
            (Some(Frame::Loop { .. }), Jump::Continue) => ended_by(&Tail::Again, machine),
            (Some(Frame::Handler { .. }), Jump::Break) => ended_by(&Tail::Fell, machine),
            (Some(Frame::Handler { .. }), Jump::Continue) | (None, _) => {
                self.module.error(
                    machine.span,
                    "rydshift: a `break` or `continue` of an async body that leaves no construct it is in",
                );
                unchanged()
            }
        }
    }
}

/// Which jump a `break` or a `continue` is.
#[derive(Clone, Copy)]
enum Jump {
    Break,
    Continue,
}
