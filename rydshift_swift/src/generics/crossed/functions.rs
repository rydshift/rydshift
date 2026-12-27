//! A function value crossing a call, and a `&mut` of a place that holds one.

use rydshift_ir::generics::GenericParamId;
use rydshift_ir::std_item::StdType;
use rydshift_ir::std_sites::LibrarySite;
use rydshift_ir::symbol::{SpanId, StdPanicSite};
use rydshift_ir::types::Type;

use super::super::handed::valued::referred_params;
use super::{ERASED_UNBOUND, Instantiation, Toward};
use crate::body::Lowering;
use crate::body::locations::std_location;
use crate::runtime::Runtime;
use crate::runtime::owning::owning_of;
use crate::runtime::thrown::panics;
use crate::swift::{Argument, Expression as SwiftExpression, Statement, Type as SwiftType};
use crate::types::passed::WrittenFor;

impl Lowering<'_, '_> {
    /// `value`, a function value of `declared`, or a box of one, as one of the side `toward`: a
    /// function that crosses what it is handed back, calls `value` with it and crosses what it
    /// gives.
    pub(super) fn crossed_function(
        &mut self,
        value: SwiftExpression,
        declared: &Type,
        instantiation: &Instantiation,
        toward: Toward,
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        let owning = match toward {
            Toward::Callee => self.module.is_owning(&instantiation.instantiated(declared)),
            Toward::Caller => self.module.callee_owning(declared, instantiation),
        };
        self.crossed_callable(value, declared, (instantiation, toward), owning, span, out)
    }

    /// `value`, a function value the caller holds as a Swift function, as the `Owning` the callee
    /// takes `param`, which `declared` is, as.
    pub(super) fn crossed_to_owning(
        &mut self,
        value: SwiftExpression,
        declared: &Type,
        param: &GenericParamId,
        instantiation: &Instantiation,
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        let instantiated = instantiation.instantiated(declared);
        let owned = self.owning_moved_in(value, &instantiated, span, out)?;
        self.crossed_owned(
            owned,
            (declared, &instantiated),
            param,
            instantiation,
            span,
            out,
        )
    }

    /// `owned`, the `Owning` of a function value of `instantiated` at the caller, called as the
    /// callee calls `param`, which `declared` is.
    pub(super) fn crossed_owned(
        &mut self,
        owned: SwiftExpression,
        (declared, instantiated): (&Type, &Type),
        param: &GenericParamId,
        instantiation: &Instantiation,
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        if self.module.lends_place_to(param, instantiation) {
            return self.crossed_callable(
                owned,
                declared,
                (instantiation, Toward::Callee),
                true,
                span,
                out,
            );
        }
        // A fold's folder is called with no locations, as the runtime calls it.
        let erased = instantiation
            .erased
            .iter()
            .find(|erased| erased.param == *param);
        let located = erased.is_none_or(|erased| erased.located);
        // Generic code is given a reference to a type parameter whose place it does not keep as
        // the value.
        let valued = erased.is_some_and(|erased| {
            let mut given = Vec::new();
            erased.output.shared_pointees(&mut given);
            given.iter().any(|pointee| {
                matches!(pointee, Type::Parameter(_) | Type::Projection { .. })
                    && !self.module.addressed_pointee(pointee)
            })
        });
        let gives = if valued {
            WrittenFor::Values
        } else {
            WrittenFor::Own
        };
        if !located || self.module.takes_locations(instantiated) {
            Some(owned)
        } else {
            let referred = erased.map(referred_params).unwrap_or_default();
            self.located_callable_giving(owned, (instantiated, gives), &referred, span, out)
        }
    }

    /// `value`, of `declared`, a function value or a parameter the callee takes as one, crossed
    /// toward a side: the runtime's `Owning` of the function where `source_owning`.
    pub(in crate::generics) fn crossed_callable(
        &mut self,
        value: SwiftExpression,
        declared: &Type,
        (instantiation, toward): (&Instantiation, Toward),
        source_owning: bool,
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        let (params, output, located) = match declared {
            Type::Function {
                params,
                output,
                caller,
                ..
            } => (params.clone(), (**output).clone(), caller.tracks()),
            // A box of a function, as a `dyn Fn` is held, is the `Owning` of it on both sides.
            Type::Std(StdType::Box, held)
                if let Some(Type::Function {
                    params,
                    output,
                    caller,
                    ..
                }) = held.first() =>
            {
                (params.clone(), (**output).clone(), caller.tracks())
            }
            Type::Parameter(param) => {
                let Some(erased) = instantiation
                    .erased
                    .iter()
                    .find(|erased| erased.param == *param)
                else {
                    self.module.error(span, ERASED_UNBOUND);
                    return None;
                };
                (erased.params.clone(), erased.output.clone(), erased.located)
            }
            Type::Unit
            | Type::Never
            | Type::Bool
            | Type::Char
            | Type::Str
            | Type::Int(_)
            | Type::Float(_)
            | Type::Reference { .. }
            | Type::RawPointer { .. }
            | Type::Tuple(_)
            | Type::Array { .. }
            | Type::Slice(_)
            | Type::Adt(..)
            | Type::Std(..)
            | Type::Projection { .. }
            | Type::TraitObject(_)
            | Type::Host(_) => {
                self.module.error(
                    span,
                    "rydshift: a function value crossing generic code that is no function",
                );
                return None;
            }
        };
        let instantiated = &instantiation.instantiated(declared);
        let target = self.settle(value, out);
        let target_owning = match toward {
            Toward::Callee => self.module.callee_owning(declared, instantiation),
            Toward::Caller => self.module.is_owning(instantiated),
        };
        // Generic code takes a parameter as a plain function only where rustc proves it has no
        // glue, which it is `Copy` for, and a closure with glue is never `Copy`.
        if toward == Toward::Callee
            && source_owning
            && !target_owning
            && self.module.has_glue(instantiated, span)?
        {
            self.module.error(
                span,
                "rydshift: a closure with glue handed where generic code takes a function with none",
            );
            return None;
        }
        // The caller's side of an erased parameter takes the locations only where it tracks.
        let instantiated_located = self.module.takes_locations(instantiated);
        let source_located = located && (toward == Toward::Caller || instantiated_located);
        let target_located = located && (toward == Toward::Callee || instantiated_located);
        let mut taken = Vec::new();
        let mut body = Vec::new();
        let mut handed = Vec::new();
        // The function made lives on the side it crosses to, which hands it what that side holds
        // of each parameter, crossed back to the side `value` takes it on.
        for param in &params {
            let (_, held) = self.sides(param, instantiation, toward, span)?;
            let name = self.fresh("argument");
            taken.push((name.clone(), held));
            handed.push(self.crossed(
                SwiftExpression::name(&name),
                param,
                instantiation,
                toward.back(),
                span,
                &mut body,
            )?);
        }
        if target_located {
            for name in ["caller", "trait_caller"] {
                let name = self.fresh(name);
                taken.push((name.clone(), Runtime::Location.ty(Vec::new())));
                if source_located {
                    handed.push(SwiftExpression::name(&name));
                }
            }
        } else if source_located {
            // What the caller holds tracks nothing, so the location it is handed is never read.
            let location = std_location(StdPanicSite::Library(LibrarySite::FnCall));
            handed.push(location.clone());
            handed.push(location);
        }
        // Where both sides are `Owning`, the new one is adapted from the old, which it drops and
        // is made again of.
        let adapted = (source_owning && target_owning).then(|| self.fresh("adapted"));
        let callee = adapted
            .as_ref()
            .map_or_else(|| target.clone(), |name| SwiftExpression::name(name));
        let called = if source_owning {
            callee.clone().member("call").call(handed).tried()
        } else {
            callee.clone().call(handed).tried()
        };
        let given = self.crossed(called, &output, instantiation, toward, span, &mut body)?;
        body.push(Statement::Return(Some(given)));
        let (_, to) = self.sides(&output, instantiation, toward, span)?;
        let signature = SwiftType::Function {
            params: taken.iter().map(|(_, ty)| ty.clone()).collect(),
            throws: Some(Box::new(crate::runtime::thrown::panic_type())),
            output: Box::new(to.clone()),
        };
        let function = SwiftExpression::Closure {
            params: taken,
            throws: Some(panics()),
            output: to,
            body,
        };
        if !target_owning {
            return Some(function);
        }
        let Some(adapted) = adapted else {
            return Some(owning_of(function));
        };
        let from = if toward == Toward::Callee && !self.module.is_owning(instantiated) {
            self.module.owned_type(instantiated, span)?
        } else {
            self.sides(declared, instantiation, toward, span)?.0
        };
        Some(
            target
                .member("adapted")
                .call(vec![SwiftExpression::Closure {
                    params: vec![(adapted, from)],
                    throws: None,
                    output: signature,
                    body: vec![Statement::Return(Some(function))],
                }]),
        )
    }

    /// `value`, a `&mut` of a place of `declared`, as one of the side `toward`: a `MutRef` that
    /// reads the place crossed toward that side, each object of the runtime's in it a view of the
    /// place's (`placed.rs`), and writes it what it is handed crossed back.
    pub(super) fn crossed_place(
        &mut self,
        value: SwiftExpression,
        declared: &Type,
        instantiation: &Instantiation,
        toward: Toward,
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        let place = self.settle(value, out).member("value");
        self.crossed_target(place, declared, instantiation, toward, span)
    }

    /// The `MutRef` of `target`, a place of `declared`, as the side `toward` holds it.
    pub(super) fn crossed_target(
        &mut self,
        target: SwiftExpression,
        declared: &Type,
        instantiation: &Instantiation,
        toward: Toward,
        span: SpanId,
    ) -> Option<SwiftExpression> {
        let (_, to) = self.sides(declared, instantiation, toward, span)?;
        let mut read = Vec::new();
        let crossed = self.placed_value(
            target.clone(),
            declared,
            instantiation,
            toward,
            span,
            &mut read,
        )?;
        read.push(Statement::Return(Some(crossed)));
        let written = self.fresh("written");
        let mut write = Vec::new();
        let back = self.crossed(
            SwiftExpression::name(&written),
            declared,
            instantiation,
            toward.back(),
            span,
            &mut write,
        )?;
        write.push(Statement::Assign {
            target,
            value: back,
        });
        Some(Runtime::MutRef.value().call_with(vec![
            Argument {
                label: Some("get".to_owned()),
                value: SwiftExpression::Closure {
                    params: Vec::new(),
                    throws: None,
                    output: to.clone(),
                    body: read,
                },
            },
            Argument {
                label: Some("set".to_owned()),
                value: SwiftExpression::Closure {
                    params: vec![(written, to)],
                    throws: None,
                    output: SwiftType::unit(),
                    body: write,
                },
            },
        ]))
    }

    /// `value`, a `&mut` of an object of the runtime's of `declared` the caller holds, a box of a
    /// function, as the callee's `MutRef`: it reads the object crossed to the callee, and a write
    /// makes the object take what it is handed in place.
    pub(super) fn crossed_object_place(
        &mut self,
        value: SwiftExpression,
        declared: &Type,
        instantiation: &Instantiation,
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        let object = self.settle(value, out);
        let (_, to) = self.sides(declared, instantiation, Toward::Callee, span)?;
        let mut read = Vec::new();
        let crossed = self.crossed(
            object.clone(),
            declared,
            instantiation,
            Toward::Callee,
            span,
            &mut read,
        )?;
        read.push(Statement::Return(Some(crossed)));
        let written = self.fresh("written");
        let mut write = Vec::new();
        let assigned = self.assigned_object(
            object,
            SwiftExpression::name(&written),
            declared,
            instantiation,
            span,
            &mut write,
        )?;
        write.push(assigned);
        Some(Runtime::MutRef.value().call_with(vec![
            Argument {
                label: Some("get".to_owned()),
                value: SwiftExpression::Closure {
                    params: Vec::new(),
                    throws: None,
                    output: to.clone(),
                    body: read,
                },
            },
            Argument {
                label: Some("set".to_owned()),
                value: SwiftExpression::Closure {
                    params: vec![(written, to)],
                    throws: None,
                    output: SwiftType::unit(),
                    body: write,
                },
            },
        ]))
    }

    /// What writes `written`, the callee's value of `declared`, to `object`, the caller's object
    /// of the runtime's of it, a box of a function: the object takes the function in place, and
    /// what it owns, as Rust's write through a `&mut` of the box replaces what the box holds.
    pub(in crate::generics) fn assigned_object(
        &mut self,
        object: SwiftExpression,
        written: SwiftExpression,
        declared: &Type,
        instantiation: &Instantiation,
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<Statement> {
        let instantiated = instantiation.instantiated(declared);
        let back = self.crossed(written, declared, instantiation, Toward::Caller, span, out)?;
        let held = self.ty(&instantiated, span)?;
        let SwiftType::Named { arguments, .. } = held.clone() else {
            self.module.error(
                span,
                "rydshift: a box of a function that is no `Owning` of the runtime's",
            );
            return None;
        };
        let mut params = arguments;
        let Some(output) = params.pop() else {
            self.module.error(
                span,
                "rydshift: a box of a function that is no `Owning` of the runtime's",
            );
            return None;
        };
        let owning = self.fresh("owning");
        let function = SwiftType::Function {
            params,
            throws: Some(Box::new(crate::runtime::thrown::panic_type())),
            output: Box::new(output),
        };
        Some(Statement::Expression(object.member("assign").call(vec![
            back,
            SwiftExpression::Closure {
                params: vec![(owning.clone(), held)],
                throws: None,
                output: function,
                body: vec![Statement::Return(Some(
                    SwiftExpression::name(&owning).member("function"),
                ))],
            },
        ])))
    }
}
