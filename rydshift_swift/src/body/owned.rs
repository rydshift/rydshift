//! The locals a scope owns that have drop glue, dropped as Rust drops them: in the reverse of the
//! order they were declared in, where the scope ends, however it ends. What follows a local's
//! declaration in its scope is a `do`, whose `catch` drops the local as a panic unwinds through
//! it, and after which it is dropped where the scope ends. A `return`, a `break` or a `continue`
//! drops each local of the scopes it leaves before it leaves them; a local that may be moved out
//! of, or left that way, or that is declared without its value, has a flag that says whether it
//! holds its value.

use rydshift_ir::body::MoveSite;
use rydshift_ir::symbol::{LocalId, SpanId};
use rydshift_ir::types::Type;

use super::Lowering;
use crate::drops::drop_each;
use crate::drops::released::kept_until_here;
use crate::runtime::Runtime;
use crate::runtime::thrown::panic_type;
use crate::swift::throws::may_throw;
use crate::swift::{Catch, Expression as SwiftExpression, Literal, Statement, Type as SwiftType};

/// What a scope owns that has drop glue: a local of the body's, or a value only the translation
/// holds, such as what a `for` loop iterates, with what declares what holds it and what drops it.
#[derive(Clone)]
enum Holding {
    Local {
        local: LocalId,
        ty: Type,
    },
    Value {
        declared: Vec<Statement>,
        dropped: Vec<Statement>,
    },
}

/// Whether what a scope owns holds its value as the scope begins: a local declared without its
/// value holds none until it is given one.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Initially {
    Holding,
    Empty,
}

/// What one scope of `owning_layers` owns, and the span of the parameter whose pattern moves
/// parts of them out, where they are a parameter's.
pub(crate) struct Layer {
    pub(crate) locals: Vec<(LocalId, String)>,
    pub(crate) bound: Option<SpanId>,
}

impl Layer {
    /// The parameter or loop item `local`, held in `name`, bound at `span`.
    pub(crate) fn parameter(local: LocalId, name: String, span: SpanId) -> Layer {
        Layer {
            locals: vec![(local, name)],
            bound: Some(span),
        }
    }

    /// What a pattern binds.
    pub(crate) fn bindings(locals: Vec<(LocalId, String)>) -> Layer {
        Layer {
            locals,
            bound: None,
        }
    }
}

/// A local or a value of a scope that has drop glue.
pub(super) struct Owned {
    holding: Holding,
    /// The Swift name of what holds its value.
    name: String,
    span: SpanId,
    /// Whether it still holds its value.
    flag: String,
    /// Whether anything reads the flag: a move clears it, and a way out of the scope drops the
    /// local through it.
    flagged: bool,
    initially: Initially,
}

/// The locals one scope owns.
#[derive(Default)]
pub(super) struct DropScope {
    owned: Vec<Owned>,
}

/// How deep what owns values is: the scopes that own locals, and the scopes of temporaries.
#[derive(Clone, Copy)]
pub(super) struct Depth {
    pub(super) drops: usize,
    pub(super) temporaries: usize,
}

impl Depth {
    /// What a `return` leaves: everything.
    pub(super) const FUNCTION: Depth = Depth {
        drops: 0,
        temporaries: 0,
    };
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
                if self.released.contains(&local) {
                    owned.push(Owned {
                        flag: self.fresh(&format!("live_{name}")),
                        holding: Holding::Value {
                            declared: Vec::new(),
                            dropped: vec![kept_until_here(&name)],
                        },
                        name,
                        span: declared_span,
                        flagged: false,
                        initially: Initially::Holding,
                    });
                }
                continue;
            }
            // A part that moves out on its own is held while its flag says so.
            let parts = self.declare_part_flags(local, &ty, declared_span, out)?;
            self.part_flags.extend(parts);
            let flag = self.fresh(&format!("live_{name}"));
            // One declared without its value holds it once its flag says so.
            let initially = if self.unset.contains(&name) {
                Initially::Empty
            } else {
                Initially::Holding
            };
            owned.push(Owned {
                holding: Holding::Local { local, ty },
                name,
                span: declared_span,
                flag,
                flagged: initially == Initially::Empty,
                initially,
            });
        }
        self.own(owned, span, out, inner)
    }

    /// Lowers `inner` with each of `layers` owned by a scope inside the one before it: what a
    /// parameter's pattern binds is dropped before what it leaves of the parameter, and each
    /// parameter after those that follow it. Where a layer is a parameter whose pattern moves
    /// parts out of it, those parts are taken as its scope begins.
    pub(crate) fn owning_layers(
        &mut self,
        layers: Vec<Layer>,
        span: SpanId,
        out: &mut Vec<Statement>,
        inner: impl FnOnce(&mut Self, &mut Vec<Statement>) -> Option<()>,
    ) -> Option<()> {
        let mut layers = layers.into_iter();
        let Some(first) = layers.next() else {
            return inner(self, out);
        };
        let rest: Vec<_> = layers.collect();
        let held: Vec<LocalId> = first.locals.iter().map(|(local, _)| *local).collect();
        self.owning(first.locals, span, out, move |lowering, owned| {
            // A pattern that binds the whole of what it is matched against moves it out.
            if let Some(bound) = first.bound {
                for local in held {
                    lowering.moved(local, bound, owned);
                }
                lowering.mark_moved_parts(MoveSite::Evaluated(bound), bound, owned)?;
            }
            lowering.owning_layers(rest, span, owned, inner)
        })
    }

    /// Lowers `inner` with `values`, each its Swift name and what drops it, owned by its scope as
    /// `owning` owns locals.
    pub(crate) fn owning_values(
        &mut self,
        values: Vec<(String, Vec<Statement>)>,
        span: SpanId,
        out: &mut Vec<Statement>,
        inner: impl FnOnce(&mut Self, &mut Vec<Statement>) -> Option<()>,
    ) -> Option<()> {
        let mut owned = Vec::new();
        for (name, dropped) in values {
            let flag = self.fresh(&format!("live_{name}"));
            owned.push(Owned {
                holding: Holding::Value {
                    declared: Vec::new(),
                    dropped,
                },
                name,
                span,
                flag,
                flagged: false,
                initially: Initially::Holding,
            });
        }
        self.own(owned, span, out, inner)
    }

    /// Hands the scope at `scope`, which `own_scope` opened, a value it owns from here on: held
    /// in `name`, which `declared` declares before the scope's code, and dropped by `dropped`.
    pub(super) fn own_extended(
        &mut self,
        scope: usize,
        name: String,
        declared: Vec<Statement>,
        dropped: Vec<Statement>,
        span: SpanId,
    ) -> Option<()> {
        let flag = self.fresh(&format!("live_{name}"));
        let Some(owning) = self.drops.get_mut(scope) else {
            self.module
                .error(span, "rydshift: a value handed to a scope that is not open");
            return None;
        };
        owning.owned.push(Owned {
            holding: Holding::Value { declared, dropped },
            name,
            span,
            flag,
            flagged: false,
            initially: Initially::Holding,
        });
        Some(())
    }

    /// The drops of what the innermost `let` being lowered has extended to the rest of its block
    /// so far, the last made first.
    pub(super) fn extended_drops(&self) -> Vec<Vec<Statement>> {
        let extended = self
            .letting
            .last()
            .and_then(|scope| self.drops.get(*scope))
            .map(|scope| scope.owned.as_slice())
            .unwrap_or_default();
        extended
            .iter()
            .rev()
            .filter_map(|owned| match &owned.holding {
                Holding::Value { dropped, .. } => Some(dropped.clone()),
                Holding::Local { .. } => None,
            })
            .collect()
    }

    /// The drop of what `owned` holds.
    fn holding_drop(&self, owned: &Owned) -> Option<Vec<Statement>> {
        match &owned.holding {
            Holding::Local { local, ty } => {
                self.local_drop(*local, ty, self.local_read(owned.name.clone()), owned.span)
            }
            Holding::Value { dropped, .. } => Some(dropped.clone()),
        }
    }

    fn own(
        &mut self,
        owned: Vec<Owned>,
        span: SpanId,
        out: &mut Vec<Statement>,
        inner: impl FnOnce(&mut Self, &mut Vec<Statement>) -> Option<()>,
    ) -> Option<()> {
        if owned.is_empty() {
            return inner(self, out);
        }
        self.own_scope(owned, span, out, inner)
    }

    /// Lowers `inner` in a scope that owns `owned`, and whatever `own_extended` hands it while
    /// `inner` is lowered: a scope that ends owning nothing is its code alone.
    pub(super) fn own_scope(
        &mut self,
        owned: Vec<Owned>,
        span: SpanId,
        out: &mut Vec<Statement>,
        inner: impl FnOnce(&mut Self, &mut Vec<Statement>) -> Option<()>,
    ) -> Option<()> {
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
        if scope.owned.is_empty() {
            out.extend(body);
            return flows;
        }
        for owned in &scope.owned {
            if let Holding::Value { declared, .. } = &owned.holding {
                out.extend(declared.iter().cloned());
            }
        }
        for owned in scope.owned.iter().filter(|owned| owned.flagged) {
            out.push(Statement::Var {
                name: owned.flag.clone(),
                ty: Some(SwiftType::named("Swift", &["Bool"])),
                value: Some(SwiftExpression::Literal(Literal::Bool(
                    owned.initially == Initially::Holding,
                ))),
            });
        }
        let mut unwound = Vec::new();
        let mut ended = Vec::new();
        for owned in scope.owned.iter().rev() {
            let dropped = self.holding_drop(owned)?;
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
                    body: self.unwinding_catch(&panic, unwound),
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

    /// What leaving everything deeper than `depth` drops first: each local still holding its
    /// value and each temporary made since, the innermost scope's first, each in the reverse of
    /// the order it was declared or made in.
    pub(super) fn exits(&mut self, depth: Depth) -> Option<Vec<Statement>> {
        let mut statements = Vec::new();
        for level in (depth.drops..=self.drops.len()).rev() {
            for dropped in self.temporaries_leaving(depth.temporaries, level)? {
                statements.extend(dropped);
            }
            let Some(scope) = level.checked_sub(1).filter(|_| level > depth.drops) else {
                continue;
            };
            let mut pending = Vec::new();
            for owned in self
                .drops
                .get_mut(scope)
                .into_iter()
                .flat_map(|scope| scope.owned.iter_mut())
                .rev()
            {
                owned.flagged = true;
                pending.push(Owned {
                    holding: owned.holding.clone(),
                    name: owned.name.clone(),
                    span: owned.span,
                    flag: owned.flag.clone(),
                    flagged: true,
                    initially: owned.initially,
                });
            }
            for owned in pending {
                let dropped = self.holding_drop(&owned)?;
                let flag = owned.flag;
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
        }
        Some(statements)
    }

    /// The flag that says `local` still holds its value, where it may move out or be given its
    /// value late: one a scope owns, which is then declared, or one a closure took.
    pub(super) fn local_flag(&mut self, local: LocalId) -> Option<String> {
        let moves = self
            .body
            .local(local)
            .is_some_and(|declared| !declared.usage.moves.is_empty());
        let owned = self
            .drops
            .iter_mut()
            .flat_map(|scope| scope.owned.iter_mut())
            .find(|owned| matches!(owned.holding, Holding::Local { local: held, .. } if held == local));
        match owned {
            Some(owned) if moves || owned.initially == Initially::Empty => {
                owned.flagged = true;
                Some(owned.flag.clone())
            }
            Some(_) => None,
            None if moves => self.captured.get(&local).cloned(),
            None => None,
        }
    }

    /// How deep what owns values is now, which a target a jump goes to records.
    pub(super) fn drop_depth(&self) -> Depth {
        Depth {
            drops: self.drops.len(),
            temporaries: self.temporaries.len(),
        }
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
            .find(|owned| matches!(owned.holding, Holding::Local { local: held, .. } if held == local));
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
