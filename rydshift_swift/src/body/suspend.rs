//! An async block, and an `async fn`'s body: a subclass of the runtime's future, whose state
//! selects the private method split at each suspension; and `yield`, which gives the context the
//! poll after it hands the body.

mod borrowed;
mod step;

use rydshift_ir::expression::{ClosureKind, Expression, ExpressionKind};
use rydshift_ir::item::Param as IrParam;
use rydshift_ir::std_item::StdType;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use self::step::{Runs, StepNames, drop_machine, machine_step};
use super::closures::Holder;
use super::locations::CALLER;
use super::resume::lifted::Unsaved;
use super::resume::{Machine, lifted, suspends_in};
use super::scope::MachineScope;
use super::{Dest, Lowering};
use crate::drops::drop_each;
use crate::paths;
use crate::runtime::Runtime;
use crate::runtime::cancellation::cancels;
use crate::swift::retyped::retype_declaration;
use crate::swift::{
    Declaration, Expression as SwiftExpression, Function, Literal, Param, Statement, Thrown,
    Type as SwiftType,
};

/// The location the poll that resumed the body was handed, read from `resumed`, the machine's
/// field of that poll's resumption.
pub(super) fn poll_location(resumed: &str) -> SwiftExpression {
    SwiftExpression::name(resumed)
        .member("caller")
        .call(Vec::new())
        .tried_as(Thrown::Cancellation)
}

impl<'ir> Lowering<'ir, '_> {
    /// An async block of `ty`, a future, whose body takes the context of the poll that runs it
    /// as `params`' one, and which takes `captures` by value, dropped once the body ends,
    /// however it ends, or with the future where it is dropped before it is first polled.
    pub(crate) fn coroutine(
        &mut self,
        expression: &'ir Expression,
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        let ExpressionKind::Closure {
            kind: ClosureKind::Coroutine { caller },
            params,
            body,
            captures,
            lent,
            ..
        } = &expression.kind
        else {
            self.module
                .error(span, "rydshift: an async body that is no coroutine");
            return None;
        };
        let Type::Std(StdType::Future, arguments) = &expression.ty else {
            self.module.error(
                span,
                "rydshift: an async block of a type that is no future's",
            );
            return None;
        };
        let (Some(output), [context]) = (arguments.first(), params.as_slice()) else {
            self.module.error(
                span,
                "rydshift: an async block of other than one output and the context it is polled with",
            );
            return None;
        };
        let mut taken = self.take(captures, Holder::Machine, span, out)?;
        self.lend(lent, span, out, &mut taken)?;
        self.borrow_locals(body, span, out, &mut taken)?;
        // The flags of what the body owns are the machine's, which it is made with.
        let flags = std::mem::take(&mut taken.flags);
        let ended = Runtime::StepEnd.ty(vec![self.ty(output, span)?]);
        // A `#[track_caller]` body reads the location of the poll that resumed it, which each
        // step sets.
        let located = caller.tracks().then(|| self.fresh(CALLER));
        let state_name = self.fresh("state");
        let resumed = self.fresh("resumed");
        let machine = Machine::new(
            ended.clone(),
            span,
            located.clone(),
            state_name.clone(),
            resumed.clone(),
        );
        let outer = located
            .clone()
            .map(|name| std::mem::replace(&mut self.caller, name));
        self.enter_machine(taken.lent.iter().map(|(local, ..)| *local).collect());
        let started = self.inside(&taken, true, |lowering| {
            lowering.async_body(context, body, &machine)
        });
        let places = self.leave_machine();
        if let Some(outer) = outer {
            self.caller = outer;
        }
        let started = started?;
        let mut scope = self.machine_scope.clone().unwrap_or_else(|| MachineScope {
            generics: Vec::new(),
            requirements: Vec::new(),
            inputs: Vec::new(),
            conforming: None,
        });
        // The witness a trait's default runs in is handed as its type, which Swift infers the
        // machine's from.
        let witness = scope
            .conforming
            .is_some()
            .then(|| self.fresh("selfWitness"));
        let mut inputs: Vec<Param> = witness
            .iter()
            .map(|name| Param {
                escaping: true,
                label: None,
                name: name.clone(),
                ty: SwiftType::Metatype(Box::new(SwiftType::Conforming)),
                inout: false,
            })
            .chain(scope.inputs.into_iter().filter(|param| !param.inout))
            .collect();
        inputs.extend(
            taken
                .copies
                .iter()
                .chain(&taken.lent)
                .map(|(_, name, ty)| Param {
                    escaping: true,
                    label: None,
                    name: name.clone(),
                    ty: ty.clone(),
                    inout: false,
                }),
        );
        inputs.extend(places.into_iter().map(|(name, ty)| Param {
            escaping: true,
            label: None,
            name,
            ty,
            inout: false,
        }));
        let named = self.module.machines_named.get();
        self.module.machines_named.set(named.saturating_add(1));
        let machine_name = self.fresh(&format!("Future_{named}"));
        let initial = Function {
            name: "resume_0".to_owned(),
            is_static: false,
            generics: Vec::new(),
            params: Vec::new(),
            throws: Some(cancels()),
            output: ended.clone(),
            requirements: Vec::new(),
            body: Some(started),
        };
        let mut functions = vec![initial];
        functions.extend(machine.take_steps());
        let states = functions.len();
        let cleanup = drop_each(self.owned_drops(&taken, span)?);
        let output_type = self.ty(output, span)?;
        functions.push(drop_machine(cleanup));
        // The resumption each step reads is the machine's, which `step` sets for the poll, and
        // so is each flag of what the body owns, which the machine is made with.
        let mut provided = vec![Param {
            escaping: true,
            label: None,
            name: resumed.clone(),
            ty: Runtime::Resumption.ty(Vec::new()),
            inout: false,
        }];
        let mut flag_values = Vec::new();
        for flag in flags {
            let Statement::Var {
                name,
                ty: Some(ty),
                value: Some(value),
            } = flag
            else {
                self.module.error(
                    span,
                    "rydshift: a flag of what an async body owns with no value",
                );
                return None;
            };
            provided.push(Param {
                escaping: true,
                label: None,
                name: name.clone(),
                ty,
                inout: false,
            });
            flag_values.push((name, value));
        }
        let lifted = match lifted::body(functions, &inputs, &provided) {
            Ok(lifted) => lifted,
            Err(Unsaved::Untyped(local)) => {
                self.module.error(
                    span,
                    format!(
                        "rydshift: an async body keeps `{local}` across a suspension with no Swift type to save it as"
                    ),
                );
                return None;
            }
            Err(Unsaved::Ambiguous(local)) => {
                self.module.error(
                    span,
                    format!(
                        "rydshift: an async body keeps `{local}` across a suspension, and binds that name more than once"
                    ),
                );
                return None;
            }
        };
        let runs = if self.module.on_main_actor.get() {
            Runs::MainActor
        } else {
            Runs::AnyThread
        };
        let step = machine_step(
            &StepNames {
                states,
                state: state_name.clone(),
                resumed,
                resumption: self.fresh("resumption"),
                ended: self.fresh("ended"),
                panic: self.fresh("panic"),
                value: self.fresh("value"),
                machine: self.fresh("machine"),
                class: machine_name.clone(),
            },
            output_type.clone(),
            ended,
            runs,
        );
        let mut members = vec![Declaration::Stored {
            name: state_name.clone(),
            ty: SwiftType::named("Swift", &["UInt32"]),
        }];
        members.extend(lifted.fields);
        let mut initialized = Vec::new();
        for input in &inputs {
            if lifted.lifted.contains(&input.name) {
                initialized.push(Statement::Assign {
                    target: SwiftExpression::SelfValue.member(&input.name),
                    value: if lifted.placed.contains(&input.name) {
                        SwiftExpression::TypeName(Runtime::Place.ty(Vec::new()))
                            .call(vec![SwiftExpression::name(&input.name)])
                    } else {
                        SwiftExpression::name(&input.name)
                    },
                });
            }
        }
        // Every other field starts empty, and each flag as what owns it.
        for name in &lifted.lifted {
            if inputs.iter().any(|input| input.name == *name) {
                continue;
            }
            // A flag a closure of the body names is held in its place.
            let value = match flag_values.iter().find(|(flag, _)| flag == name) {
                Some((_, value)) if lifted.placed.contains(name) => {
                    SwiftExpression::TypeName(Runtime::Place.ty(Vec::new()))
                        .call(vec![value.clone()])
                }
                Some((_, value)) => value.clone(),
                None => SwiftExpression::Literal(Literal::Nil),
            };
            initialized.push(Statement::Assign {
                target: SwiftExpression::SelfValue.member(name),
                value,
            });
        }
        initialized.push(Statement::Assign {
            target: SwiftExpression::SelfValue.member(&state_name),
            value: SwiftExpression::Typed {
                literal: Literal::Integer {
                    magnitude: 0,
                    negative: false,
                },
                ty: SwiftType::named("Swift", &["UInt32"]),
            },
        });
        initialized.push(Statement::Expression(SwiftExpression::SuperInit));
        // A machine made with nothing has the parameters of its base class's own initializer.
        members.push(if inputs.is_empty() {
            Declaration::OverridingInitializer {
                params: Vec::new(),
                body: initialized,
            }
        } else {
            Declaration::Initializer {
                params: inputs.clone(),
                body: initialized,
            }
        });
        // A body of the main actor's runs its steps there, which `step`, its base class's, reaches
        // through `OnMainActor`.
        for function in lifted.functions {
            let private = Declaration::Private(function);
            members.push(match runs {
                Runs::MainActor => Declaration::MainActor(Box::new(private)),
                Runs::AnyThread => private,
            });
        }
        members.push(Declaration::Override(step));
        let outer = scope.generics.clone();
        if let Some(conforming) = &scope.conforming {
            scope.generics.insert(0, conforming.generic());
        }
        let mut declaration = Declaration::FinalClass {
            name: machine_name.clone(),
            generics: scope.generics,
            superclass: Runtime::Future.ty(vec![output_type]),
            requirements: scope.requirements,
            members,
        };
        if let Some(conforming) = &scope.conforming {
            retype_declaration(&mut declaration, &|ty| conforming.outside(ty, &outer));
        }
        self.module.machines.borrow_mut().push(declaration);
        let mut path = paths::namespace(self.module.module);
        path.push(machine_name);
        let constructor = SwiftExpression::qualified(&path)?;
        Some(
            constructor.call(
                inputs
                    .into_iter()
                    .map(|param| {
                        if witness.as_ref() == Some(&param.name) {
                            SwiftExpression::Metatype(SwiftType::Conforming)
                        } else {
                            SwiftExpression::name(&param.name)
                        }
                    })
                    .collect(),
            ),
        )
    }

    /// What the first step of an async body runs: the context the poll hands it bound to the
    /// body's parameter, then the body, split at each suspension.
    fn async_body(
        &mut self,
        context: &'ir IrParam,
        body: &'ir Expression,
        machine: &Machine,
    ) -> Option<Vec<Statement>> {
        let (name, bound) = self.param_binding(context)?;
        let owned = vec![(context.local, self.local(context.local, context.span)?)];
        let mut lowered = bound;
        // What follows its value never runs: it returns, or never ends.
        // A closure, or the body a future polls, gives what it returns as its value.
        let returns_addressed = std::mem::replace(&mut self.returns_addressed, false);
        let _ = self.owning(owned, machine.span, &mut lowered, |lowering, inner| {
            lowering.lower_into(body, &Dest::Return, inner)
        });
        self.returns_addressed = returns_addressed;
        let polled = SwiftExpression::name(&machine.resumed)
            .member("polled")
            .call(Vec::new())
            .tried_as(Thrown::Cancellation);
        // The context is the poll's, which each suspension sets again; a body that never suspends
        // never reads it.
        let mut statements = vec![if suspends_in(&lowered) {
            Statement::Var {
                name,
                ty: Some(self.ty(&context.ty, context.span)?),
                value: Some(polled),
            }
        } else {
            Statement::Assign {
                target: SwiftExpression::name("_"),
                value: polled,
            }
        }];
        // Each suspension sets it again; a body that never suspends reads only the first poll's.
        if let Some(caller) = &machine.caller {
            let name = caller.clone();
            let ty = Some(Runtime::Location.ty(Vec::new()));
            let value = Some(poll_location(&machine.resumed));
            statements.push(if suspends_in(&lowered) {
                Statement::Var { name, ty, value }
            } else {
                Statement::Let { name, ty, value }
            });
        }
        statements.extend(self.machine_storage());
        statements.extend(lowered);
        self.resumable_body(statements, machine)
    }

    /// `yield value`: where the async body suspends until the next poll, which gives the context
    /// that poll hands it.
    pub(crate) fn suspended(
        &mut self,
        value: &'ir Expression,
        ty: &Type,
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        // Only a coroutine's body holds a `yield`, and every one lowers suspending.
        if !self.suspending {
            self.module.error(
                span,
                "rydshift: a `yield` outside the body of a coroutine, which every coroutine's lowers suspending",
            );
            return None;
        }
        self.lower_into(value, &Dest::Discard, out)?;
        let into = self.fresh("polled");
        out.push(Statement::Var {
            name: into.clone(),
            ty: Some(self.ty(ty, span)?),
            value: None,
        });
        out.push(Statement::Suspend { into: into.clone() });
        Some(SwiftExpression::Name(into))
    }
}
