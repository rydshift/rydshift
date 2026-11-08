//! A method called through a trait object, and a trait object made the object of a supertrait.

use rydshift_ir::call::{Proof, ProofSource, TraitId};
use rydshift_ir::expression::Expression;
use rydshift_ir::item::RequirementCaller;
use rydshift_ir::std_item::StdType;
use rydshift_ir::symbol::{CallerLocation, SpanId, SymbolId};
use rydshift_ir::types::{TraitObject, Type};

use super::declaration::object_method_name;
use super::made::{Pointer, pointer_of, unpinned};
use super::shape::{Formatted, Inherited, Receiver};
use super::standard::Standard;
use crate::body::Lowering;
use crate::runtime::{Runtime, panics};
use crate::swift::{Expression as SwiftExpression, Statement, Type as SwiftType};
use crate::types::{changed_in_place, mutable_reference_is_object};

/// What a call through a trait object hands its method, and where the call is.
pub(crate) struct ObjectCallSite<'ir, 'output> {
    pub(crate) caller: Option<CallerLocation>,
    pub(crate) arguments: &'ir [Expression],
    pub(crate) output: &'output Type,
    pub(crate) span: SpanId,
}

impl<'ir> Lowering<'ir, '_> {
    /// A call of the method `method` through a trait object, which `proof` proves by its vtable,
    /// at its steps of supertraits from the object's own trait: the closure the object holds,
    /// reached through the reference or the box the call is handed as its receiver.
    pub(crate) fn object_call(
        &mut self,
        method: SymbolId,
        proof: &Proof,
        site: ObjectCallSite<'ir, '_>,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        let ObjectCallSite {
            caller,
            arguments,
            output,
            span,
        } = site;
        let (
            ProofSource::Vtable { supertraits: steps },
            Type::TraitObject(object),
            TraitId::User(called),
        ) = (
            &proof.source,
            &proof.trait_ref.self_ty,
            proof.trait_ref.trait_id,
        )
        else {
            self.module.error(
                span,
                "rydshift: a call through a vtable of other than a trait object of the crate's",
            );
            return None;
        };
        let shape = self.module.object_shape_at(called, Some(span))?;
        let Some(held) = shape
            .methods
            .iter()
            .find(|held| held.method.symbol == method)
        else {
            return self.module.unsupported(
                Some(span),
                "a method called through a trait object that takes its receiver other than by reference or in a box",
            );
        };
        let receiver = arguments.first().map(|first| &first.ty);
        let passed: Vec<bool> = (0..arguments.len())
            .map(|position| {
                position != 0
                    && crate::items::inout::requirement_place(held.method, position).is_some()
            })
            .collect();
        let mut passed_arguments = self.passed_arguments(&passed, arguments, span, out)?;
        let mut values = std::mem::take(&mut passed_arguments.values).into_iter();
        let Some(reference) = values.next() else {
            self.module.error(
                span,
                "rydshift: a call of a method of a trait object without its receiver",
            );
            return None;
        };
        let counted = match held.receiver {
            Receiver::Counted => Some(reference.clone()),
            Receiver::Shared | Receiver::Mutable | Receiver::Boxed => None,
        };
        let base = self.object_base(receiver, reference, span)?;
        let reached = self.supertrait_object(base, object, steps, None, span)?;
        let mut values: Vec<_> = counted.into_iter().chain(values).collect();
        // Only a method the trait declares tracked is handed the location through a trait
        // object; for one an impl alone tracks, Rust's shim hands the impl's definition.
        match (held.method.caller, caller) {
            (RequirementCaller::Tracked, Some(caller)) => {
                values.push(self.caller_location(caller, span)?);
            }
            (RequirementCaller::Tracked, None) => {
                self.module.error(
                    span,
                    "rydshift: a call of a tracked method through a trait object without its caller location",
                );
                return None;
            }
            (RequirementCaller::Own | RequirementCaller::ImplTracked, _) => {
                self.caller_consumed |= caller.is_some();
            }
        }
        let Some(trait_name) = self.module.symbol_name(called) else {
            self.module
                .error(span, "rydshift: a trait the symbol table does not name");
            return None;
        };
        let called = reached
            .member(&object_method_name(&trait_name, &held.name))
            .call(values)
            .tried();
        self.finish_passed(passed_arguments.deferred, called, output, span, out)
    }

    /// The trait object `reference`, a call's receiver of `receiver`, refers to: a shared
    /// reference to it, or its place, is the object, a `&mut` of it the runtime's `MutRef` of it
    /// where it does not change in place, and a box holds it. A box is consumed: the method is
    /// handed the box the object was made of, and the object's glue is never run.
    pub(crate) fn object_base(
        &self,
        receiver: Option<&Type>,
        reference: SwiftExpression,
        span: SpanId,
    ) -> Option<SwiftExpression> {
        match receiver {
            Some(Type::Reference { mutable, pointee })
                if *mutable && !mutable_reference_is_object(pointee) =>
            {
                Some(reference.member("value"))
            }
            Some(Type::Reference { .. } | Type::TraitObject(_)) => Some(reference),
            Some(Type::Std(StdType::Box | StdType::Rc, _)) => Some(reference.member("value")),
            // A pinned box is the box; `as_mut` and `as_ref` give the object a pin's pointer
            // reaches, whose holder writes through to where it was made.
            Some(Type::Std(StdType::Pin, pinned)) => Some(
                if matches!(pinned.first(), Some(Type::Std(StdType::Box, _))) {
                    reference.member("value")
                } else {
                    reference
                },
            ),
            Some(
                Type::Unit
                | Type::Never
                | Type::Bool
                | Type::Char
                | Type::Str
                | Type::Int(_)
                | Type::Float(_)
                | Type::Parameter(_)
                | Type::Projection { .. }
                | Type::Tuple(_)
                | Type::Array { .. }
                | Type::Slice(_)
                | Type::Function { .. }
                | Type::Adt(..)
                | Type::Std(..)
                | Type::Host(_),
            )
            | None => {
                self.module.error(
                    span,
                    "rydshift: a call through a trait object of a receiver other than a reference or a box",
                );
                None
            }
        }
    }

    /// The object of the supertrait `steps` reach from `object`'s trait, of `base`, a trait
    /// object of it: each holds its supertraits'.
    pub(super) fn supertrait_object(
        &mut self,
        base: SwiftExpression,
        object: &TraitObject,
        steps: &[TraitId],
        mut glue: Option<SwiftExpression>,
        span: SpanId,
    ) -> Option<SwiftExpression> {
        if let TraitId::Std(owner) = object.trait_id
            && let Some(standard) = Standard::of(owner)
            && let [step] = steps
            && let Some(formatted) = Formatted::of(*step)
            && standard.formats().contains(&formatted)
        {
            let witness = standard
                .runtime()
                .ty(Vec::new())
                .member(formatted.witness(), Vec::new());
            let render = self.format_closure(witness, base);
            let glue = glue.take().unwrap_or(SwiftExpression::Closure {
                params: Vec::new(),
                throws: Some(panics()),
                output: SwiftType::unit(),
                body: Vec::new(),
            });
            let runtime = match formatted {
                Formatted::Display => Runtime::DynDisplay,
                Formatted::Debug => Runtime::DynDebug,
            };
            return Some(runtime.value().call(vec![render, glue]));
        }
        let TraitId::User(own) = object.trait_id else {
            self.module.error(
                span,
                "rydshift: a standard trait-object supertrait traversal is not Error formatting",
            );
            return None;
        };
        let mut current = Some(own);
        let mut reached = base;
        for step in steps {
            if let Some(formatted) = Formatted::of(*step) {
                let Some(symbol) = current else {
                    self.module
                        .error(span, "rydshift: a supertrait a trait object does not hold");
                    return None;
                };
                let shape = self.module.object_shape_at(symbol, Some(span))?;
                if !shape.formats.contains(&formatted) {
                    self.module
                        .error(span, "rydshift: a supertrait a trait object does not hold");
                    return None;
                }
                reached = self.formatted_supertrait(reached, formatted, glue.take());
                current = None;
                continue;
            }
            let held = match current {
                Some(symbol) => self
                    .module
                    .object_shape_at(symbol, Some(span))?
                    .supertraits
                    .into_iter()
                    .find(|supertrait| supertrait.trait_id() == *step),
                // `Any` has no supertraits.
                None => None,
            };
            let Some(supertrait) = held else {
                if let TraitId::Std(_) = step {
                    return self.module.unsupported(
                        Some(span),
                        "a trait object's supertrait of the standard library's",
                    );
                }
                self.module
                    .error(span, "rydshift: a supertrait a trait object does not hold");
                return None;
            };
            reached = match supertrait.inherited {
                Inherited::User(_) => reached,
                Inherited::Any => reached.member("dynAny").call(Vec::new()),
                Inherited::Iterator => reached
                    .member(if glue.take().is_some() {
                        "owningIterator"
                    } else {
                        "borrowedIterator"
                    })
                    .call(Vec::new()),
            };
            current = match supertrait.inherited {
                Inherited::User(inherited) => Some(inherited),
                Inherited::Any | Inherited::Iterator => None,
            };
        }
        Some(reached)
    }

    /// The formatting supertrait object of `object`, retaining `glue` where an owning object is
    /// upcast and otherwise dropping nothing.
    fn formatted_supertrait(
        &mut self,
        object: SwiftExpression,
        formatted: Formatted,
        glue: Option<SwiftExpression>,
    ) -> SwiftExpression {
        let formatter = self.fresh("formatter");
        let (runtime, method) = match formatted {
            Formatted::Display => (Runtime::DynDisplay, "Display_fmt"),
            Formatted::Debug => (Runtime::DynDebug, "Debug_fmt"),
        };
        let render = SwiftExpression::Closure {
            params: vec![(formatter.clone(), Runtime::Formatter.ty(Vec::new()))],
            throws: Some(panics()),
            output: Runtime::FmtResult.ty(Vec::new()),
            body: vec![Statement::Return(Some(
                object
                    .clone()
                    .member(method)
                    .call(vec![SwiftExpression::Name(formatter)])
                    .tried(),
            ))],
        };
        let glue = glue.unwrap_or(SwiftExpression::Closure {
            params: Vec::new(),
            throws: Some(panics()),
            output: SwiftType::unit(),
            body: Vec::new(),
        });
        runtime.value().call(vec![render, glue])
    }

    /// `operand`, a trait object behind a box or a reference, as the object of the supertrait
    /// `proof` proves by its vtable, behind the same pointer: the one it holds, which drops the
    /// value where it owns it.
    pub(crate) fn upcast_object(
        &mut self,
        operand: &'ir Expression,
        proof: &Proof,
        ty: &Type,
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        let (ProofSource::Vtable { supertraits }, Type::TraitObject(object)) =
            (&proof.source, &proof.trait_ref.self_ty)
        else {
            self.module.error(
                span,
                "rydshift: a trait-object upcast lacks its source object's vtable proof",
            );
            return None;
        };
        if let (Type::Std(StdType::Rc, sources), Type::Std(StdType::Rc, targets)) =
            (unpinned(&operand.ty), unpinned(ty))
            && let (Some(source @ Type::TraitObject(_)), Some(target @ Type::TraitObject(_))) =
                (sources.first(), targets.first())
        {
            let value = self.value(operand, out)?;
            let place = self.fresh("place");
            let base = SwiftExpression::Name(place.clone()).member("value");
            let glue = SwiftExpression::Closure {
                params: Vec::new(),
                throws: Some(panics()),
                output: SwiftType::unit(),
                body: vec![Statement::Expression(
                    base.clone().member("drop").call(Vec::new()).tried(),
                )],
            };
            let inner = self.supertrait_object(base, object, supertraits, Some(glue), span)?;
            let making = SwiftExpression::Closure {
                params: vec![(place, Runtime::MutRef.ty(vec![self.ty(source, span)?]))],
                throws: None,
                output: self.ty(target, span)?,
                body: vec![Statement::Return(Some(inner))],
            };
            return Some(value.member("unsized").call(vec![making]));
        }
        // An object a pointer reaches, borrowed again, is the object, as a shared borrow of it is.
        let reborrowed = if matches!(operand.ty, Type::TraitObject(_)) {
            match ty {
                Type::Reference { mutable: false, .. } => Some(Pointer::Shared),
                Type::Reference { mutable: true, .. } => Some(Pointer::Mutable),
                Type::Unit
                | Type::Never
                | Type::Bool
                | Type::Char
                | Type::Str
                | Type::Int(_)
                | Type::Float(_)
                | Type::Parameter(_)
                | Type::Projection { .. }
                | Type::Tuple(_)
                | Type::Array { .. }
                | Type::Slice(_)
                | Type::Function { .. }
                | Type::Adt(..)
                | Type::Std(..)
                | Type::TraitObject(_)
                | Type::Host(_) => None,
            }
        } else {
            None
        };
        let pointed = if let Some(pointer) = reborrowed {
            Some((pointer, &operand.ty))
        } else {
            pointer_of(&operand.ty, ty)
        };
        let Some((pointer, pointee)) = pointed else {
            self.module.error(
                span,
                "rydshift: rustc produced a trait-object upcast outside a box, an Rc, a reference or Pin wrappers",
            );
            return None;
        };
        let value = self.value(operand, out)?;
        match pointer {
            Pointer::Boxed => {
                let base = value.member("value");
                let glue = SwiftExpression::Closure {
                    params: Vec::new(),
                    throws: Some(panics()),
                    output: SwiftType::unit(),
                    body: vec![Statement::Expression(
                        base.clone().member("drop").call(Vec::new()).tried(),
                    )],
                };
                let inner = self.supertrait_object(base, object, supertraits, Some(glue), span)?;
                Some(SwiftExpression::TypeName(self.ty(ty, span)?).call(vec![inner]))
            }
            Pointer::Shared => self.supertrait_object(value, object, supertraits, None, span),
            Pointer::Mutable => {
                let base = if reborrowed.is_some() || mutable_reference_is_object(pointee) {
                    value
                } else {
                    value.member("value")
                };
                let inner = self.supertrait_object(base, object, supertraits, None, span)?;
                self.unwritten_reference(inner, ty, span, out)
            }
        }
    }
}
