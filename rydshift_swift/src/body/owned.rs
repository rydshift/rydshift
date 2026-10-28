//! The locals a scope owns that have drop glue, dropped as Rust drops them: in the reverse of the
//! order they were declared in, where the scope ends, however it ends. What follows a local's
//! declaration in its scope is a `do`, whose `catch` drops the local as a panic unwinds through
//! it, and after which it is dropped where the scope ends. A `return`, a `break` or a `continue`
//! drops each local of the scopes it leaves before it leaves them; a local that may be moved out
//! of, or left that way, has a flag that says whether it still holds its value.

use rydshift_ir::symbol::{LocalId, SpanId};
use rydshift_ir::types::Type;

use super::Lowering;
use crate::drops::drop_each;
use crate::runtime::{Runtime, panic_type};
use crate::swift::throws::may_throw;
use crate::swift::{Catch, Expression as SwiftExpression, Literal, Statement, Type as SwiftType};

/// A local of a scope that has drop glue.
pub(super) struct Owned {
    local: LocalId,
    /// The Swift name of what holds its value.
    name: String,
    ty: Type,
    span: SpanId,
    /// Whether it still holds its value.
    flag: String,
    /// Whether anything reads the flag: a move clears it, and a way out of the scope drops the
    /// local through it.
    flagged: bool,
}

/// The locals one scope owns.
#[derive(Default)]
pub(super) struct DropScope {
    owned: Vec<Owned>,
}

impl<'ir> Lowering<'ir, '_> {
    /// Lowers `inner` with `locals`, which their Swift names hold, owned by its scope: dropped
    /// when it ends, as a panic unwinds through it, and on each way out of it.
    pub(crate) fn owning(
        &mut self,
        locals: Vec<(LocalId, String)>,
        span: SpanId,
        out: &mut Vec<Statement>,
        inner: impl FnOnce(&mut Self, &mut Vec<Statement>) -> Option<()>,
    ) -> Option<()> {
        let mut owned = Vec::new();
        for (local, name) in locals {
            let Some(declared) = self.body.local(local) else {
                self.module.error(
                    span,
                    "rydshift: a scope owns a local its body does not declare",
                );
                return None;
            };
            let (ty, declared_span) = (declared.ty.clone(), declared.span);
            if !self.module.has_glue(&ty, declared_span)? {
                continue;
            }
            if !self.body.moved_parts(local).is_empty() {
                return self.module.unsupported(
                    Some(declared_span),
                    "a value with a destructor that a part of it moves out of",
                );
            }
            let flag = self.fresh(&format!("live_{name}"));
            owned.push(Owned {
                local,
                name,
                ty,
                span: declared_span,
                flag,
                flagged: false,
            });
        }
        if owned.is_empty() {
            return inner(self, out);
        }
        self.drops.push(DropScope { owned });
        let mut body = Vec::new();
        let flows = inner(self, &mut body);
        let Some(scope) = self.drops.pop() else {
            self.module.error(
                span,
                "rydshift: a scope's drops were lost while it was lowered",
            );
            return None;
        };
        for owned in scope.owned.iter().filter(|owned| owned.flagged) {
            out.push(Statement::Var {
                name: owned.flag.clone(),
                ty: Some(SwiftType::named("Swift", &["Bool"])),
                value: Some(SwiftExpression::Literal(Literal::Bool(true))),
            });
        }
        let mut unwound = Vec::new();
        let mut ended = Vec::new();
        for owned in scope.owned.iter().rev() {
            let dropped = self.module.drop_value(
                &owned.ty,
                SwiftExpression::Name(owned.name.clone()),
                owned.span,
            )?;
            let guarded = guarded(owned, dropped);
            unwound.extend(guarded.clone());
            ended.push(guarded);
        }
        if may_throw(&body) {
            let panic = self.fresh("panic");
            out.push(Statement::Do {
                label: None,
                body,
                catch: Some(Catch {
                    name: panic.clone(),
                    thrown: panic_type(),
                    body: vec![
                        Statement::Expression(Runtime::Panics.value().member("unwinding").call(
                            vec![
                                SwiftExpression::Name(panic.clone()),
                                SwiftExpression::Closure {
                                    params: Vec::new(),
                                    throws: Some(panic_type()),
                                    output: SwiftType::unit(),
                                    body: unwound,
                                },
                            ],
                        )),
                        Statement::Throw(SwiftExpression::Name(panic)),
                    ],
                }),
            });
        } else {
            out.extend(body);
        }
        if flows.is_some() {
            out.extend(drop_each(ended));
        }
        flows
    }

    /// What leaves every scope deeper than `depth` drops first: each local still holding its
    /// value, the innermost scope's first, each in the reverse of the order it was declared in.
    pub(super) fn exits(&mut self, depth: usize) -> Option<Vec<Statement>> {
        let mut statements = Vec::new();
        let mut pending = Vec::new();
        for scope in self.drops.iter_mut().skip(depth).rev() {
            for owned in scope.owned.iter_mut().rev() {
                owned.flagged = true;
                pending.push((
                    owned.flag.clone(),
                    owned.name.clone(),
                    owned.ty.clone(),
                    owned.span,
                ));
            }
        }
        for (flag, name, ty, span) in pending {
            let dropped = self
                .module
                .drop_value(&ty, SwiftExpression::Name(name), span)?;
            statements.push(Statement::If {
                condition: holds(&flag),
                then: std::iter::once(Statement::Assign {
                    target: SwiftExpression::Name(flag),
                    value: SwiftExpression::Literal(Literal::Bool(false)),
                })
                .chain(dropped)
                .collect(),
                otherwise: None,
            });
        }
        Some(statements)
    }

    /// How deep the scopes that own locals are now, which a target a jump goes to records.
    pub(super) fn drop_depth(&self) -> usize {
        self.drops.len()
    }

    /// Notes that `local` moves out where the expression at `span` reads it: a local a scope owns
    /// no longer holds its value, and is not dropped.
    pub(super) fn moved(&mut self, local: LocalId, span: SpanId, out: &mut Vec<Statement>) {
        if !self.body.moves_local_at(local, span) {
            return;
        }
        let owned = self
            .drops
            .iter_mut()
            .flat_map(|scope| scope.owned.iter_mut())
            .find(|owned| owned.local == local);
        if let Some(owned) = owned {
            owned.flagged = true;
            out.push(Statement::Assign {
                target: SwiftExpression::Name(owned.flag.clone()),
                value: SwiftExpression::Literal(Literal::Bool(false)),
            });
        } else if let Some(flag) = self.captured.get(&local) {
            out.push(Statement::Assign {
                target: SwiftExpression::Name(flag.clone()),
                value: SwiftExpression::Literal(Literal::Bool(false)),
            });
        }
    }

    /// `return value`, after what the function's scopes own is dropped: the value is computed
    /// first, as Rust computes it before it drops anything.
    pub(super) fn returning(
        &mut self,
        value: Option<(SwiftExpression, &Type)>,
        out: &mut Vec<Statement>,
    ) -> Option<()> {
        let exits = self.exits(0)?;
        if exits.is_empty() {
            out.push(Statement::Return(value.map(|(value, _)| value)));
            return Some(());
        }
        let value = match value {
            Some((value, ty)) => {
                let ty = self.module.swift_type(ty, None)?;
                let result = self.fresh("result");
                out.push(Statement::Let {
                    name: result.clone(),
                    ty: Some(ty),
                    value: Some(value),
                });
                Some(SwiftExpression::Name(result))
            }
            None => None,
        };
        out.extend(exits);
        out.push(Statement::Return(value));
        Some(())
    }
}

impl Lowering<'_, '_> {
    /// `return value`, of a value that reads nothing a scope owns, after what the function's
    /// scopes own is dropped.
    pub(super) fn returning_settled(
        &mut self,
        value: SwiftExpression,
        out: &mut Vec<Statement>,
    ) -> Option<()> {
        let exits = self.exits(0)?;
        out.extend(exits);
        out.push(Statement::Return(Some(value)));
        Some(())
    }
}

/// `dropped`, the drop of `owned`, run only while it holds its value.
fn guarded(owned: &Owned, dropped: Vec<Statement>) -> Vec<Statement> {
    if !owned.flagged {
        return dropped;
    }
    vec![Statement::If {
        condition: holds(&owned.flag),
        then: dropped,
        otherwise: None,
    }]
}

/// The flag `flag`, read as the runtime's `Live.holds` reads it.
fn holds(flag: &str) -> SwiftExpression {
    Runtime::Live
        .value()
        .member("holds")
        .call(vec![SwiftExpression::name(flag)])
}
