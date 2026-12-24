//! Closures, and calls of the values a closure or a function is. What a closure takes by value
//! is copied into a variable of its own where it is made; what it borrows it reads where it is,
//! which a Swift closure captures by reference. One whose clone copies what it holds is made by a
//! function of what it takes (`remade.rs`).

mod called;
mod copies;
mod functions;
mod lent;
mod opaque;
mod remade;

use rydshift_ir::expression::{Capture, ClosureKind, Expression};
use rydshift_ir::item::Param;
use rydshift_ir::places::Keeping;
use rydshift_ir::symbol::{LocalId, SpanId};
use rydshift_ir::types::{Captures, Cloning, Type};

use super::addressed_references::copied::copy_lent;
use super::locations::CALLER;
use super::owned::Layer;
use super::parts::PartFlag;
use super::{Dest, Lowering};
use crate::SwiftCodegen;
use crate::drops::drop_each;
use crate::runtime::Runtime;
use crate::runtime::thrown::panics;
use crate::swift::{
    Argument, Expression as SwiftExpression, Literal, Statement, Type as SwiftType,
};

impl SwiftCodegen<'_> {
    /// Whether a closure that holds `captures` and is cloned as `cloning` is the runtime's
    /// `Owning`: it owns a value with glue, or a clone makes it again from clones of what it
    /// holds, which a Swift closure cannot be.
    pub(crate) fn owning_closure(&self, captures: &Captures, cloning: Cloning) -> bool {
        self.owns(captures) || cloning == Cloning::Remakes
    }
}

/// The label of what an `Owning` of `kind` drops. An async closure's future takes it over where a
/// call consumes the closure.
fn drop_label(kind: ClosureKind) -> &'static str {
    match kind {
        ClosureKind::AsyncFunction => "futureDrops",
        ClosureKind::Function | ClosureKind::StandardFunction | ClosureKind::Coroutine { .. } => {
            "drop"
        }
    }
}

/// What holds the values a closure or an async block takes.
#[derive(Clone, Copy)]
pub(super) enum Holder {
    /// A closure, which shares the variable each is copied into with the code that makes it.
    Closure,
    /// An async block's machine, which is handed each copy and holds it in a field of its own.
    Machine,
}

/// What a closure or an async block takes by value: each capture's local and the variable its
/// copy is, and those with glue it owns.
#[derive(Default)]
pub(super) struct Taken<'ir> {
    pub(super) copies: Vec<(LocalId, String, SwiftType)>,
    /// The parts of locals it borrows shared, each read into a constant of its own where it is
    /// made, which its body reads and which own nothing.
    pub(super) lent: Vec<(LocalId, String, SwiftType)>,
    pub(super) owned: Vec<Owned<'ir>>,
    /// The flag of each part of what it owns that moves out on its own in its body.
    part_flags: Vec<PartFlag>,
    /// The declaration of each flag, which the code that makes a closure declares around it and
    /// an async body's machine holds as a field of its own.
    pub(super) flags: Vec<Statement>,
}

/// A value with glue a closure took: its local, its variable, the flag that says the closure still
/// holds it, and its type.
pub(super) struct Owned<'ir> {
    local: LocalId,
    name: String,
    flag: String,
    ty: &'ir Type,
}

/// What a closure is written as: its kind, its parameters and body, what it takes by value and
/// what it borrows.
pub(crate) struct ClosureParts<'ir> {
    pub(crate) kind: ClosureKind,
    pub(crate) params: &'ir [Param],
    pub(crate) body: &'ir Expression,
    pub(crate) captures: &'ir [Capture],
    pub(crate) lent: &'ir [Capture],
}

impl<'ir> Lowering<'ir, '_> {
    /// A closure of `ty` with the parameters and body of `parts`, which takes its captures by
    /// value and borrows what it is lent. One that owns a value with glue is the runtime's
    /// `Owning`, whose drop drops each of them it still holds, in the order it took them: a move
    /// out of one in its body clears the flag that says so.
    pub(crate) fn closure(
        &mut self,
        parts: ClosureParts<'ir>,
        ty: &Type,
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        let ClosureParts {
            kind,
            params,
            body,
            captures,
            lent,
        } = parts;
        let Type::Function {
            output,
            captures: owned_types,
            caller,
            ..
        } = ty
        else {
            self.module
                .error(span, "rydshift: a closure of a type that is no function's");
            return None;
        };
        let mut taken = self.take(captures, Holder::Closure, span, out)?;
        self.lend(lent, span, out, &mut taken)?;
        out.append(&mut taken.flags);
        let tracked = caller.tracks();
        let lowered = self.inside(&taken, false, |lowering| {
            lowering.closure_body(params, body, output, tracked, span)
        });
        // One that captures is bound to a constant before it is handed on: Swift's optimizer fails
        // on a literal of a typed-throws closure that captures a constant handed to a generic
        // parameter.
        let lowered = lowered?;
        // Swift's SILGen crashes on a function value that takes a tuple handed to the pack of an
        // `Owning`, which a closure written where it is handed does not.
        let tupled = if let SwiftExpression::Closure {
            params,
            throws,
            output,
            ..
        } = &lowered
            && params
                .iter()
                .any(|(_, ty)| matches!(ty, SwiftType::Tuple(parts) if !parts.is_empty()))
        {
            Some((params.clone(), throws.clone(), output.clone()))
        } else {
            None
        };
        let function = if captures.is_empty() && lent.is_empty() {
            lowered
        } else {
            self.spill(lowered, out)
        };
        if !self.module.owns(owned_types) {
            return Some(function);
        }
        let function = match tupled {
            Some((params, throws, output))
                if !matches!(function, SwiftExpression::Closure { .. }) =>
            {
                let forwarded: Vec<(String, SwiftType)> = params
                    .iter()
                    .enumerate()
                    .map(|(position, (_, ty))| (format!("forwarded{position}"), ty.clone()))
                    .collect();
                let called = function.call_with(
                    forwarded
                        .iter()
                        .map(|(name, _)| Argument {
                            label: None,
                            value: SwiftExpression::name(name),
                        })
                        .collect(),
                );
                let called = if throws.is_some() {
                    called.tried()
                } else {
                    called
                };
                SwiftExpression::Closure {
                    params: forwarded,
                    throws,
                    output,
                    body: vec![Statement::Return(Some(called))],
                }
            }
            Some(_) | None => function,
        };
        Some(Runtime::Owning.value().call_with(vec![
            Argument {
                label: None,
                value: function,
            },
            Argument {
                label: Some(drop_label(kind).to_owned()),
                value: self.owned_drop(&taken, span)?,
            },
        ]))
    }

    /// What a closure or an async block takes by value of `captures`, each copied into a variable
    /// of its own where it is made, which its body reads through the local, with a flag of each
    /// that has glue that says the closure still holds it.
    pub(super) fn take(
        &mut self,
        captures: &'ir [Capture],
        holder: Holder,
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<Taken<'ir>> {
        let mut taken = Taken::default();
        for capture in captures {
            let value = if self.module.held_reference(&capture.value.ty) {
                self.addressed(&capture.value, Keeping::Local(capture.local), out)?
            } else {
                self.value(&capture.value, out)?
            };
            self.hold(capture, value, holder, span, out, &mut taken)?;
        }
        Some(taken)
    }

    /// Holds `value`, what `capture` takes, in a variable of its own, which the body reads
    /// through the local, with a flag where it has glue that says the closure still holds it.
    pub(super) fn hold(
        &mut self,
        capture: &'ir Capture,
        value: SwiftExpression,
        holder: Holder,
        span: SpanId,
        out: &mut Vec<Statement>,
        taken: &mut Taken<'ir>,
    ) -> Option<()> {
        let ty = self.ty(&capture.value.ty, span)?;
        let wanted = self
            .body
            .local(capture.local)
            .map_or_else(|| "captured".to_owned(), |declared| declared.name.clone());
        let name = self.fresh(&wanted);
        taken.copies.push((capture.local, name.clone(), ty.clone()));
        // A copy the body changes is a variable a closure shares; a machine is handed it.
        let shared = match holder {
            Holder::Closure => self.copy_variable(capture.local),
            Holder::Machine => false,
        };
        out.push(if shared {
            Statement::Var {
                name: name.clone(),
                ty: Some(ty),
                value: Some(value),
            }
        } else {
            Statement::Let {
                name: name.clone(),
                ty: Some(ty),
                value: Some(value),
            }
        });
        if self.module.has_glue(&capture.value.ty, span)? {
            taken.part_flags.extend(self.declare_part_flags(
                capture.local,
                &capture.value.ty,
                span,
                &mut taken.flags,
            )?);
            let flag = self.fresh(&format!("owned_{name}"));
            taken.flags.push(Statement::Var {
                name: flag.clone(),
                ty: Some(SwiftType::named("Swift", &["Bool"])),
                value: Some(SwiftExpression::Literal(Literal::Bool(true))),
            });
            taken.owned.push(Owned {
                local: capture.local,
                name,
                flag,
                ty: &capture.value.ty,
            });
        }
        Some(())
    }

    /// Runs `lower` on the body of a closure or async block that took `taken`: its body reads
    /// each capture through its local and leaves none of the scopes or the loops of the code
    /// around it, owning nothing a closure around it took; `suspending` where it is async.
    pub(super) fn inside<T>(
        &mut self,
        taken: &Taken<'ir>,
        suspending: bool,
        lower: impl FnOnce(&mut Self) -> T,
    ) -> T {
        let previous: Vec<(LocalId, Option<String>)> = taken
            .copies
            .iter()
            .chain(&taken.lent)
            .map(|(local, name, _)| (*local, self.rename(*local, name.clone())))
            .collect();
        let drops = std::mem::take(&mut self.drops);
        let temporaries = std::mem::take(&mut self.temporaries);
        let letting = std::mem::take(&mut self.letting);
        let targets = std::mem::take(&mut self.targets);
        let captured = std::mem::replace(
            &mut self.captured,
            taken
                .owned
                .iter()
                .map(|owned| (owned.local, owned.flag.clone()))
                .collect(),
        );
        let outer = std::mem::replace(&mut self.suspending, suspending);
        let part_flags = std::mem::replace(
            &mut self.part_flags,
            taken.part_flags.iter().cloned().collect(),
        );
        let lowered = lower(self);
        self.drops = drops;
        self.temporaries = temporaries;
        self.letting = letting;
        self.targets = targets;
        self.captured = captured;
        self.suspending = outer;
        self.part_flags = part_flags;
        for (local, name) in previous.into_iter().rev() {
            self.restore(local, name);
        }
        lowered
    }

    /// What drops what a closure or an async block still holds of `taken`, in the order it took
    /// them.
    pub(super) fn owned_drop(
        &mut self,
        taken: &Taken<'ir>,
        span: SpanId,
    ) -> Option<SwiftExpression> {
        // What a closure owns it drops by the flags of its own parts.
        let outer = std::mem::replace(
            &mut self.part_flags,
            taken.part_flags.iter().cloned().collect(),
        );
        let dropped = self.owned_drops(taken, span);
        self.part_flags = outer;
        Some(SwiftExpression::Closure {
            params: Vec::new(),
            throws: Some(panics()),
            output: SwiftType::unit(),
            body: drop_each(dropped?),
        })
    }

    /// The drop of each value of `taken` the closure still holds, in the order it took them.
    pub(super) fn owned_drops(
        &self,
        taken: &Taken<'ir>,
        span: SpanId,
    ) -> Option<Vec<Vec<Statement>>> {
        let mut dropped = Vec::new();
        for owned in &taken.owned {
            let glue = self.local_drop(
                owned.local,
                owned.ty,
                SwiftExpression::name(&owned.name),
                span,
            )?;
            dropped.push(vec![Statement::If {
                condition: Runtime::Live
                    .value()
                    .member("holds")
                    .call(vec![SwiftExpression::name(&owned.flag)]),
                then: std::iter::once(Statement::Assign {
                    target: SwiftExpression::name(&owned.flag),
                    value: SwiftExpression::Literal(Literal::Bool(false)),
                })
                .chain(glue)
                .collect(),
                otherwise: None,
            }]);
        }
        Some(dropped)
    }

    fn closure_body(
        &mut self,
        params: &'ir [Param],
        body: &'ir Expression,
        output: &Type,
        tracked: bool,
        span: SpanId,
    ) -> Option<SwiftExpression> {
        let mut statements = Vec::new();
        let mut swift_params = Vec::new();
        let mut layers = Vec::new();
        // A closure the standard library calls with other than the addressed references a
        // parameter takes hands it their values, which have no place the back end names.
        let fed = self
            .std_closures
            .iter()
            .find(|(at, _)| *at == span)
            .map(|(_, fed)| fed.clone());
        for param in params {
            // One lent a copy of the item the call holds keeps the place the copy lies in.
            let mut copied = None;
            let valued = match (&param.ty, &fed) {
                (Type::Reference { pointee, .. }, Some(fed))
                    if self.module.held_reference(&param.ty) && fed.as_ref() != Some(&param.ty) =>
                {
                    copied = self.param_lent_copy(param.local, pointee, Some(fed));
                    if copied.is_some() {
                        self.refer_local(param.local);
                    } else {
                        self.value_local(param.local);
                    }
                    Some(pointee.as_ref())
                }
                _ => {
                    self.refer_local(param.local);
                    None
                }
            };
            let bound = self.bound_param(param)?;
            // Swift infers the hidden concrete type of an opaque result when the closure leaves
            // its parameter annotation out.
            let ty = self.ty(valued.unwrap_or(&param.ty), param.span)?;
            match copied {
                Some(size) => {
                    let handed = self.fresh("handed");
                    statements.push(Statement::Let {
                        name: bound.name,
                        ty: None,
                        value: Some(copy_lent(SwiftExpression::name(&handed), size)),
                    });
                    swift_params.push((handed, ty));
                }
                None => swift_params.push((bound.name, ty)),
            }
            statements.extend(bound.statements);
            layers.push(Layer::parameter(
                param.local,
                self.local(param.local, param.span)?,
                param.span,
            ));
            layers.push(Layer::bindings(bound.bindings));
        }
        // A `#[track_caller]` closure takes the location each call hands it, last, which its
        // body reads as its caller's.
        let outer = if tracked {
            let name = self.fresh(CALLER);
            let trait_caller = self.fresh("trait_caller");
            swift_params.push((name.clone(), Runtime::Location.ty(Vec::new())));
            swift_params.push((trait_caller.clone(), Runtime::Location.ty(Vec::new())));
            Some((
                std::mem::replace(&mut self.caller, name),
                self.trait_caller.replace(trait_caller),
            ))
        } else {
            None
        };
        // What follows its value never runs: it returns, or never ends.
        // A closure, or the body a future polls, gives what it returns as its value.
        let held_output = self.module.held_reference(output);
        let returns_addressed = std::mem::replace(&mut self.returns_addressed, held_output);
        let _ = self.owning_layers(layers, span, &mut statements, |lowering, inner| {
            lowering.lower_into(body, &Dest::Return, inner)
        });
        self.returns_addressed = returns_addressed;
        if let Some((caller, trait_caller)) = outer {
            self.caller = caller;
            self.trait_caller = trait_caller;
        }
        Some(SwiftExpression::Closure {
            params: swift_params,
            throws: Some(panics()),
            output: self.ty(output, span)?,
            body: statements,
        })
    }
}
