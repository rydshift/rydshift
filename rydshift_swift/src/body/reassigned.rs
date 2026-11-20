//! An assignment to a place that holds a value with a destructor, as Rust's drop elaboration
//! makes it: the value the place still holds is dropped, then the new one written, which a
//! destructor that panics writes too as it unwinds; a local or a part of one that moved out
//! drops nothing, and holds its value again once it is written.

use rydshift_ir::body::PartStep;
use rydshift_ir::expression::{Expression, ExpressionKind};
use rydshift_ir::symbol::{LocalId, SpanId};

use super::Lowering;
use crate::runtime::Runtime;
use crate::runtime::thrown::{panic_type, panics};
use crate::swift::throws::may_throw;
use crate::swift::{Catch, Expression as SwiftExpression, Literal, Statement, Type as SwiftType};

/// The local a place is in, and the path of the part of it the place is: `None` for a place
/// behind a reference or in a collection.
fn local_path(target: &Expression) -> Option<(LocalId, Vec<PartStep>)> {
    if let ExpressionKind::Local(local) = &target.kind {
        return Some((*local, Vec::new()));
    }
    let (base, step) = if let ExpressionKind::Field {
        base,
        variant,
        field,
        ..
    } = &target.kind
    {
        (
            base,
            PartStep::Field {
                variant: *variant,
                field: *field,
            },
        )
    } else if let ExpressionKind::TupleField { base, index } = &target.kind {
        (
            base,
            PartStep::Field {
                variant: 0,
                field: *index,
            },
        )
    } else if let ExpressionKind::StdField { base, field } = &target.kind {
        (base, PartStep::StdField(*field))
    } else {
        return None;
    };
    let (local, mut path) = local_path(base)?;
    path.push(step);
    Some((local, path))
}

impl<'ir> Lowering<'ir, '_> {
    /// `target = value`, where what `target` holds has a destructor.
    pub(super) fn assign_dropping(
        &mut self,
        target: &'ir Expression,
        value: SwiftExpression,
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<()> {
        // An object of the runtime's a `&mut` refers to gives up what it held as it takes the new
        // value, which then drops; nothing can reach the place while the old value drops.
        if let Some(object) = self.written_object(target, span, out)? {
            let replaced = self.fresh("replaced");
            out.push(Statement::Let {
                name: replaced.clone(),
                ty: Some(self.ty(&target.ty, span)?),
                value: Some(object.member("replace").call_labelled("with", value)),
            });
            out.extend(self.module.drop_value(
                &target.ty,
                SwiftExpression::Name(replaced),
                span,
            )?);
            return Some(());
        }
        // The value is made before its place; a panic as the place is found drops it.
        let value = if self.settled(&value) {
            value
        } else {
            self.spill(value, out)
        };
        let mut placing = Vec::new();
        let place = self.place(target, &mut placing)?;
        let (dropped, written) = match local_path(target) {
            Some((local, mut path)) => {
                let mut dropped =
                    self.part_drops(local, &mut path, &target.ty, place.clone(), span)?;
                let mut written = self.parts_written(local, &path);
                if path.is_empty()
                    && let Some(flag) = self.local_flag(local)
                {
                    dropped = vec![Statement::If {
                        condition: Runtime::Live
                            .value()
                            .member("holds")
                            .call(vec![SwiftExpression::name(&flag)]),
                        then: dropped,
                        otherwise: None,
                    }];
                    written.push(set(&flag));
                }
                (dropped, written)
            }
            None => (
                self.module.drop_value(&target.ty, place.clone(), span)?,
                Vec::new(),
            ),
        };
        // A local declared without its value is given one whole as the optional that holds it.
        let unset = if let ExpressionKind::Local(local) = &target.kind {
            self.locals
                .get(local)
                .filter(|name| self.unset.contains(*name))
                .map(|name| SwiftExpression::Name(name.clone()))
        } else {
            None
        };
        let destination = unset.unwrap_or(place);
        let write: Vec<Statement> = std::iter::once(Statement::Assign {
            target: destination,
            value: value.clone(),
        })
        .chain(written)
        .collect();
        let mut assigned = Vec::new();
        if may_throw(&dropped) {
            let panic = self.fresh("panic");
            assigned.push(Statement::Do {
                label: None,
                body: dropped,
                catch: Some(Catch {
                    name: panic.clone(),
                    thrown: panic_type(),
                    body: write
                        .iter()
                        .cloned()
                        .chain(std::iter::once(Statement::Throw(SwiftExpression::Name(
                            panic,
                        ))))
                        .collect(),
                }),
            });
        } else {
            assigned.extend(dropped);
        }
        assigned.extend(write);
        if !may_throw(&placing) {
            out.extend(placing);
            out.extend(assigned);
            return Some(());
        }
        // Until the value is written, a panic drops it: once its place is found it is written
        // whatever the old value's drop does.
        let held = self.fresh("held");
        let panic = self.fresh("panic");
        out.push(Statement::Var {
            name: held.clone(),
            ty: Some(SwiftType::named("Swift", &["Bool"])),
            value: Some(SwiftExpression::Literal(Literal::Bool(true))),
        });
        let dropped_value = self.module.drop_value(&target.ty, value, span)?;
        out.push(Statement::Do {
            label: None,
            body: placing
                .into_iter()
                .chain(std::iter::once(Statement::Assign {
                    target: SwiftExpression::name(&held),
                    value: SwiftExpression::Literal(Literal::Bool(false)),
                }))
                .chain(assigned)
                .collect(),
            catch: Some(Catch {
                name: panic.clone(),
                thrown: panic_type(),
                body: vec![
                    Statement::Expression(Runtime::Panics.value().member("unwinding").call(vec![
                        SwiftExpression::Name(panic.clone()),
                        SwiftExpression::Closure {
                            params: Vec::new(),
                            throws: Some(panics()),
                            output: SwiftType::unit(),
                            body: vec![Statement::If {
                                condition: Runtime::Live
                                    .value()
                                    .member("holds")
                                    .call(vec![SwiftExpression::name(&held)]),
                                then: dropped_value,
                                otherwise: None,
                            }],
                        },
                    ])),
                    Statement::Throw(SwiftExpression::Name(panic)),
                ],
            }),
        });
        Some(())
    }

    /// What says each part of `local` at or inside `path` holds its value again.
    fn parts_written(&self, local: LocalId, path: &[PartStep]) -> Vec<Statement> {
        self.part_flags
            .iter()
            .filter(|((owner, part), _)| *owner == local && part.starts_with(path))
            .map(|(_, flag)| set(flag))
            .collect()
    }
}

/// `flag = true`.
fn set(flag: &str) -> Statement {
    Statement::Assign {
        target: SwiftExpression::name(flag),
        value: SwiftExpression::Literal(Literal::Bool(true)),
    }
}
