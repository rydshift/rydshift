//! Closures, and calls of the values a closure or a function is. What a closure takes by value
//! is copied into a variable of its own where it is made; what it borrows it reads where it is,
//! which a Swift closure captures by reference. One whose clone copies what it holds is made by a
//! function of what it takes (`remade.rs`).

mod called;
mod copies;
mod remade;

use rydshift_ir::call::{Call, CallItem};
use rydshift_ir::expression::{Capture, Expression};
use rydshift_ir::item::{Function, Param};
use rydshift_ir::symbol::{LocalId, SpanId, SymbolId};
use rydshift_ir::types::{Captures, Cloning, Type};

use super::locations::CALLER;
use super::owned::Layer;
use super::parts::PartFlag;
use super::{Dest, Lowering};
use crate::SwiftCodegen;
use crate::drops::drop_each;
use crate::index::Owner;
use crate::items::inout::{handed, takes_inout};
use crate::runtime::{Runtime, panics};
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

impl<'ir> Lowering<'ir, '_> {
    /// A closure of `ty` with `params` and `body`, which takes `captures` by value. One that owns
    /// a value with glue is the runtime's `Owning`, whose drop drops each of them it still holds,
    /// in the order it took them: a move out of one in its body clears the flag that says so.
    pub(crate) fn closure(
        &mut self,
        params: &'ir [Param],
        body: &'ir Expression,
        captures: &'ir [Capture],
        lent: &'ir [Capture],
        ty: &Type,
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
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
        let function = lowered?;
        if !self.module.owns(owned_types) {
            return Some(function);
        }
        Some(Runtime::Owning.value().call_with(vec![
            Argument {
                label: None,
                value: function,
            },
            Argument {
                label: Some("drop".to_owned()),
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
            let value = self.value(&capture.value, out)?;
            self.hold(capture, value, holder, span, out, &mut taken)?;
        }
        Some(taken)
    }

    /// Reads each part of a local the closure or async block borrows of `lent` into a constant
    /// of its own where it is made, which its body reads through the part's local.
    pub(super) fn lend(
        &mut self,
        lent: &'ir [Capture],
        span: SpanId,
        out: &mut Vec<Statement>,
        taken: &mut Taken<'ir>,
    ) -> Option<()> {
        for capture in lent {
            let value = self.value(&capture.value, out)?;
            let ty = self.ty(&capture.value.ty, span)?;
            let wanted = self
                .body
                .local(capture.local)
                .map_or_else(|| "lent".to_owned(), |declared| declared.name.clone());
            let name = self.fresh(&wanted);
            out.push(Statement::Let {
                name: name.clone(),
                ty: Some(ty.clone()),
                value: Some(value),
            });
            taken.lent.push((capture.local, name, ty));
        }
        Some(())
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
        for param in params {
            let bound = self.bound_param(param)?;
            // Swift infers the hidden concrete type of an opaque result when the closure leaves
            // its parameter annotation out.
            swift_params.push((bound.name, self.ty(&param.ty, param.span)?));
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
            swift_params.push((name.clone(), Runtime::Location.ty(Vec::new())));
            swift_params.push((self.fresh("trait_caller"), Runtime::Location.ty(Vec::new())));
            Some(std::mem::replace(&mut self.caller, name))
        } else {
            None
        };
        // What follows its value never runs: it returns, or never ends.
        let _ = self.owning_layers(layers, span, &mut statements, |lowering, inner| {
            lowering.lower_into(body, &Dest::Return, inner)
        });
        if let Some(outer) = outer {
            self.caller = outer;
        }
        Some(SwiftExpression::Closure {
            params: swift_params,
            throws: Some(panics()),
            output: self.ty(output, span)?,
            body: statements,
        })
    }

    /// The function `call` names as a value: a function of the crate's that is not generic.
    pub(crate) fn function_value(
        &mut self,
        call: &'ir Call,
        span: SpanId,
    ) -> Option<SwiftExpression> {
        let CallItem::Function(symbol) = call.item else {
            self.module.error(
                span,
                "rydshift: a standard-library function value reached Swift lowering without its resolver closure",
            );
            return None;
        };
        self.function_of(symbol, Some(call), span)
    }

    /// The function of the crate's `symbol` as a value, where it is not generic.
    pub(crate) fn named_function(
        &mut self,
        symbol: SymbolId,
        span: SpanId,
    ) -> Option<SwiftExpression> {
        self.function_of(symbol, None, span)
    }

    /// The function of the crate's `symbol` as a value: its path, or, where it or its impl is
    /// generic, a closure that hands it what `call` chooses.
    fn function_of(
        &mut self,
        symbol: SymbolId,
        call: Option<&'ir Call>,
        span: SpanId,
    ) -> Option<SwiftExpression> {
        let context = self.module.context;
        let Some((owner, function)) = context.index.function(symbol) else {
            self.module.error(
                span,
                "rydshift: a function value reached Swift lowering without its indexed definition",
            );
            return None;
        };
        let impl_generic = matches!(owner, Owner::Inherent(implementation)
            if !implementation.generics.params.is_empty());
        let generic = impl_generic
            || function
                .generics
                .params
                .iter()
                .any(|param| !param.id.is_self);
        match owner {
            Owner::Inherent(implementation)
                if self.module.specializes(implementation) && generic =>
            {
                if let Some(call) = call {
                    self.generic_function_value(symbol, call, span)
                } else {
                    self.module.error(
                        span,
                        "rydshift: a generic or trait function value reached Swift lowering without its call metadata",
                    );
                    None
                }
            }
            // A specialized impl's extension is named at the concrete type it extends.
            Owner::Inherent(implementation) if self.module.specializes(implementation) => {
                let name = self.symbol_name(symbol, span)?;
                let callee = SwiftExpression::TypeName(self.ty(&implementation.self_ty, span)?)
                    .member(&name);
                self.plain_function_value(function, callee, call, span)
            }
            Owner::Module | Owner::Inherent(_) if !generic => {
                let Some(path) = context.index.path(context.krate, symbol) else {
                    self.module
                        .error(span, "rydshift: a function with no path to it");
                    return None;
                };
                self.plain_function_value(function, SwiftExpression::qualified(&path)?, call, span)
            }
            Owner::Module | Owner::Inherent(_) if let Some(call) = call => {
                self.generic_function_value(symbol, call, span)
            }
            Owner::Module | Owner::Inherent(_) | Owner::TraitImpl(_) | Owner::Trait(_) => {
                self.module.error(
                    span,
                    "rydshift: a generic or trait function value reached Swift lowering without its call metadata",
                );
                None
            }
        }
    }

    /// A non-generic function as a value, wrapping it where its Swift parameters differ from
    /// Rust's function value or where it tracks its caller.
    fn plain_function_value(
        &mut self,
        function: &'ir Function,
        callee: SwiftExpression,
        call: Option<&'ir Call>,
        span: SpanId,
    ) -> Option<SwiftExpression> {
        if !function.caller.tracks() && !takes_inout(function) {
            return Some(callee);
        }
        let mut params = Vec::new();
        let mut arguments = Vec::new();
        for (position, ty) in function.parameter_types().into_iter().enumerate() {
            let name = self.fresh("argument");
            params.push((name.clone(), self.ty(&ty, span)?));
            arguments.push(handed(function, position, SwiftExpression::Name(name)));
        }
        if function.caller.tracks() {
            let Some(call) = call else {
                self.module.error(
                    span,
                    "rydshift: a tracked function value reached Swift lowering without its reified call",
                );
                return None;
            };
            let Some(caller) = call.caller else {
                self.module.error(
                    span,
                    "rydshift: a `#[track_caller]` function as a value without its caller location",
                );
                return None;
            };
            if caller == rydshift_ir::symbol::CallerLocation::Handed {
                params.push((self.fresh("call_site"), Runtime::Location.ty(Vec::new())));
                params.push((self.caller.clone(), Runtime::Location.ty(Vec::new())));
                arguments.push(SwiftExpression::Name(self.caller.clone()));
            } else {
                arguments.push(self.caller_location(caller, span)?);
            }
        }
        Some(SwiftExpression::Closure {
            params,
            throws: Some(panics()),
            output: self.ty(&function.output, span)?,
            body: vec![Statement::Return(Some(callee.call(arguments).tried()))],
        })
    }
}
