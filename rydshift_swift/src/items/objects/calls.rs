//! A method called through a trait object, reached through the supertraits it holds.

use std::borrow::Cow;

use rydshift_ir::call::supertraits::SupertraitStep;
use rydshift_ir::call::{Proof, ProofSource, TraitId};
use rydshift_ir::expression::{Expression, ExpressionKind};
use rydshift_ir::item::RequirementCaller;
use rydshift_ir::std_item::StdTrait;
use rydshift_ir::std_item::StdType;
use rydshift_ir::symbol::{CallerLocation, SpanId, SymbolId};
use rydshift_ir::types::{TraitObject, Ty, Type};

use super::declaration::object_method_name;
use super::layout::LAYOUT;
use super::shape::{Formatted, Inherited, Receiver};
use super::standard_kinds::Standard;
use super::viewed::viewed_requirement;
use crate::body::Lowering;
use crate::generics::handed::Callee;
use crate::runtime::Runtime;
use crate::runtime::dyn_witness::DynWitness;
use crate::runtime::thrown::panics;
use crate::swift::{Expression as SwiftExpression, Statement, Type as SwiftType};
use crate::types::mutable_reference_is_object;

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
            ProofSource::Vtable {
                supertraits: steps, ..
            },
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
        let passed: Vec<bool> = (0..arguments.len())
            .map(|position| {
                position != 0
                    && crate::items::inout::requirement_place(held.method, position).is_some()
            })
            .collect();
        // A `&mut` borrow of an object, which the resolver gives the object's own type, is
        // called through the place it borrows, which the method changes: the `MutRef` of it.
        let lent_place = match arguments.first() {
            Some(Expression {
                ty: Type::TraitObject(object),
                kind:
                    ExpressionKind::Borrow {
                        mutable: true,
                        place,
                    },
                ..
            }) if matches!(held.receiver, Receiver::Mutable | Receiver::Passed) => {
                Some((object, place))
            }
            Some(_) | None => None,
        };
        let lent_type;
        let (receiver, reference, mut passed_arguments) = if let Some((object, place)) = lent_place
        {
            let lent = self.mutable_borrow(place, span, out)?;
            let lent = if self.settled(&lent) {
                lent
            } else {
                self.spill(lent, out)
            };
            lent_type = Type::Reference {
                mutable: true,
                pointee: Ty::new(Type::TraitObject(object.clone())),
            };
            let rest = self.passed_arguments(
                passed.get(1..).unwrap_or_default(),
                arguments.get(1..).unwrap_or_default(),
                span,
                out,
            )?;
            (Some(&lent_type), lent, rest)
        } else {
            let mut all = self.passed_arguments(&passed, arguments, span, out)?;
            let mut values = std::mem::take(&mut all.values).into_iter();
            let Some(reference) = values.next() else {
                self.module.error(
                    span,
                    "rydshift: a call of a method of a trait object without its receiver",
                );
                return None;
            };
            all.values = values.collect();
            (arguments.first().map(|first| &first.ty), reference, all)
        };
        // The rest of the arguments, after the receiver, as the protocol's requirement takes them.
        let Some(trait_item) = self.module.context.index.trait_item(called) else {
            self.module.error(
                span,
                "rydshift: a call through a vtable of a trait the crate does not declare",
            );
            return None;
        };
        self.lent_generic_places(
            &mut passed_arguments.values,
            (
                arguments.get(1..).unwrap_or_default(),
                held.method.params.get(1..).unwrap_or_default(),
                passed.get(1..).unwrap_or_default(),
            ),
            span,
            out,
        )?;
        let trait_arguments = std::iter::once(&proof.trait_ref.self_ty)
            .chain(proof.trait_ref.types())
            .cloned()
            .collect();
        let argument_types: Vec<&Type> = arguments
            .iter()
            .skip(1)
            .map(|argument| &argument.ty)
            .collect();
        let handed = self.object_handed(
            &mut passed_arguments.values,
            &argument_types,
            &Callee {
                parent: Some(&trait_item.generics),
                own: &held.method.generics,
                params: held
                    .method
                    .params
                    .iter()
                    .skip(1)
                    .map(Cow::Borrowed)
                    .collect(),
                lending: held.method.lending.get(1..).unwrap_or_default(),
                output: &held.method.output,
                folds: None,
                proofs: &[],
                named_at: None,
                selected: None,
                self_ty: None,
                given: Some(output),
            },
            (
                &trait_item.generics.params,
                trait_arguments,
                &object.associated,
            ),
            span,
            out,
        )?;
        passed_arguments.deferred.extend(handed.deferred);
        let values = std::mem::take(&mut passed_arguments.values).into_iter();
        // The `Rc` a method taking it is handed is the one the object is reached through, made
        // once.
        let (reference, counted) = match held.receiver {
            Receiver::Counted => {
                let made = if self.settled(&reference) {
                    reference
                } else {
                    self.spill(reference, out)
                };
                (made.clone(), Some(made))
            }
            Receiver::Shared
            | Receiver::Kept
            | Receiver::Mutable
            | Receiver::Passed
            | Receiver::Boxed => (reference, None),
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
        let trait_name = self.object_trait_name(called, span)?;
        let called = reached
            .member(&object_method_name(&trait_name, &held.name))
            .call(values)
            .tried();
        let called = self.given_back(called, handed.given, span, out)?;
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
            // A reference to what holds the object reaches it through that.
            Some(Type::Reference { pointee, .. })
                if matches!(
                    pointee.as_ref(),
                    Type::Std(StdType::Box | StdType::Rc | StdType::Pin, _)
                ) =>
            {
                self.object_base(Some(pointee), reference, span)
            }
            Some(Type::Reference { mutable, pointee })
                if *mutable && !mutable_reference_is_object(pointee) =>
            {
                Some(reference.member("value"))
            }
            Some(Type::Reference { .. } | Type::TraitObject(_)) => Some(reference),
            Some(Type::Std(StdType::Box | StdType::Rc, _)) => Some(reference.member("value")),
            // A pinned box is the box, and a pin of a `&mut` the reference, the runtime's
            // `MutRef` of the object where it does not change in place; `as_ref` gives the object
            // a pin's pointer reaches, whose holder writes through to where it was made.
            Some(Type::Std(StdType::Pin, pinned)) => Some(
                if matches!(pinned.first(), Some(Type::Std(StdType::Box, _)))
                    || matches!(pinned.first(), Some(Type::Reference { mutable: true, pointee })
                        if !mutable_reference_is_object(pointee))
                {
                    reference.member("value")
                } else {
                    reference
                },
            ),
            Some(
                Type::Unit
                | Type::RawPointer { .. }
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

    /// What the requirements of the object protocol of `declaring`'s are named for.
    fn object_trait_name(&self, declaring: SymbolId, span: SpanId) -> Option<String> {
        let name = self.module.object_trait_name(declaring);
        if name.is_none() {
            self.module
                .error(span, "rydshift: a trait the symbol table does not name");
        }
        name
    }

    /// The object of the supertrait `steps` reach from `object`'s trait, of `base`, a trait
    /// object of it: each holds its supertraits'.
    pub(crate) fn supertrait_object(
        &mut self,
        base: SwiftExpression,
        object: &TraitObject,
        steps: &[SupertraitStep],
        mut glue: Option<SwiftExpression>,
        span: SpanId,
    ) -> Option<SwiftExpression> {
        if let TraitId::Std(owner) = object.trait_id
            && let Some(standard) = Standard::of(owner)
            && let [step] = steps
            && let Some(formatted) = Formatted::of(step.trait_id)
            && standard.formats().contains(&formatted)
        {
            let witness = standard
                .runtime()
                .ty(Vec::new())
                .member(formatted.witness(), Vec::new());
            // The layout of what the object was made of, which the formatting object keeps.
            let layout = base.clone().member(LAYOUT).call(Vec::new());
            let render = self.format_closure(witness, base);
            let glue = glue.take().unwrap_or(SwiftExpression::Closure {
                params: Vec::new(),
                throws: Some(panics()),
                output: SwiftType::unit(),
                body: Vec::new(),
            });
            let runtime = match formatted {
                Formatted::Display => Runtime::Dyn(DynWitness::Display),
                Formatted::Debug => Runtime::Dyn(DynWitness::Debug),
            };
            return Some(runtime.value().call(vec![render, glue, layout]));
        }
        // An object of the standard library's is the object of a supertrait of its trait by its
        // runtime type's own upcast.
        if let TraitId::Std(owner) = object.trait_id
            && let Some(standard) = Standard::of(owner)
        {
            return self.standard_upcasts(base, standard, steps, span);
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
        for (position, step) in steps.iter().enumerate() {
            // Past an iterator, a supertrait of it is the same iterator.
            if current.is_none()
                && iterating(step.trait_id)
                && position
                    .checked_sub(1)
                    .and_then(|before| steps.get(before))
                    .is_some_and(|before| iterating(before.trait_id))
            {
                continue;
            }
            // Past a supertrait of the standard library's the object views the value as, a
            // supertrait of that is the runtime object's own upcast.
            if current.is_none()
                && let Some(TraitId::Std(viewed)) = position
                    .checked_sub(1)
                    .and_then(|before| steps.get(before))
                    .map(|before| before.trait_id)
                && let Some(standard) = Standard::of(viewed).filter(|standard| standard.viewed())
            {
                return self.standard_upcasts(
                    reached,
                    standard,
                    steps.get(position..).unwrap_or_default(),
                    span,
                );
            }
            if let Some(formatted) = Formatted::of(step.trait_id) {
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
                    .find(|supertrait| supertrait.step == *step),
                // `Any` has no supertraits.
                None => None,
            };
            let Some(supertrait) = held else {
                if let TraitId::Std(_) = step.trait_id {
                    return self.module.unsupported(
                        Some(span),
                        "a trait object's supertrait of the standard library's",
                    );
                }
                self.module
                    .error(span, "rydshift: a supertrait a trait object does not hold");
                return None;
            };
            let last = position.saturating_add(1) == steps.len();
            reached = match supertrait.inherited {
                Inherited::User(_) => reached,
                // The object of a supertrait whose protocol the object's does not refine is its
                // view of the value, which drops it as the object does where it owns it.
                Inherited::Viewed(_) => {
                    glue = None;
                    let declaring = self.object_trait_name(current?, span)?;
                    reached
                        .member(&viewed_requirement(&declaring, &supertrait.witness))
                        .call(Vec::new())
                }
                Inherited::Any => reached.member("dynAny").call(Vec::new()),
                Inherited::Iterator => reached
                    .member(if glue.take().is_some() {
                        "owningIterator"
                    } else {
                        "borrowedIterator"
                    })
                    .call(Vec::new()),
                // The object writes itself as its error does, so a formatting supertrait of the
                // error is reached on the object itself.
                Inherited::Error if !last => reached,
                Inherited::Error => self.error_supertrait(reached, glue.take()),
                // An object of a supertrait whose methods take the value only holds it, and drops
                // it as the object does where it is upcast from an owning one.
                Inherited::Held => {
                    let glue = glue.take().unwrap_or(SwiftExpression::Closure {
                        params: Vec::new(),
                        throws: Some(panics()),
                        output: SwiftType::unit(),
                        body: Vec::new(),
                    });
                    // The layout of what the object was made of, which the object keeps.
                    let layout = reached.clone().member(LAYOUT).call(Vec::new());
                    Runtime::Dyn(DynWitness::Auto)
                        .value()
                        .call(vec![glue, layout])
                }
                // The runtime's object of the supertrait, which drops the value as the object
                // does where it is upcast from an owning one.
                Inherited::Standard(_) => {
                    glue = None;
                    let declaring = self.object_trait_name(current?, span)?;
                    reached
                        .member(&viewed_requirement(&declaring, &supertrait.witness))
                        .call(Vec::new())
                }
            };
            current = match supertrait.inherited {
                Inherited::User(inherited) | Inherited::Viewed(inherited) => Some(inherited),
                Inherited::Error => current,
                Inherited::Any | Inherited::Iterator | Inherited::Standard(_) | Inherited::Held => {
                    None
                }
            };
        }
        Some(reached)
    }
}

/// Whether `trait_id` is one of the iterator traits, whose objects are the runtime's iterator.
fn iterating(trait_id: TraitId) -> bool {
    matches!(
        trait_id,
        TraitId::Std(
            StdTrait::Iterator | StdTrait::DoubleEndedIterator | StdTrait::ExactSizeIterator
        )
    )
}
