//! A method called through a trait object, and a trait object made the object of a supertrait.

use rydshift_ir::call::{Proof, ProofSource, TraitId};
use rydshift_ir::expression::Expression;
use rydshift_ir::item::RequirementCaller;
use rydshift_ir::std_item::StdType;
use rydshift_ir::symbol::{CallerLocation, SpanId, SymbolId};
use rydshift_ir::types::{TraitObject, Type};

use super::declaration::object_method_name;
use super::made::{Pointer, pointer_of};
use super::shape::Inherited;
use crate::body::Lowering;
use crate::swift::{Expression as SwiftExpression, Statement};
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
        let base = self.object_base(receiver, reference, span)?;
        let reached = self.supertrait_object(base, object, steps, span)?;
        let mut values: Vec<_> = values.collect();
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
    pub(super) fn object_base(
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
            Some(Type::Std(StdType::Box, _)) => Some(reference.member("value")),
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
        &self,
        base: SwiftExpression,
        object: &TraitObject,
        steps: &[TraitId],
        span: SpanId,
    ) -> Option<SwiftExpression> {
        let TraitId::User(own) = object.trait_id else {
            return self.module.unsupported(
                Some(span),
                "a trait object of a trait of the standard library's",
            );
        };
        let mut current = Some(own);
        let mut reached = base;
        for step in steps {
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
            };
            current = match supertrait.inherited {
                Inherited::User(inherited) => Some(inherited),
                Inherited::Any => None,
            };
        }
        Some(reached)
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
            return self
                .module
                .unsupported(Some(span), "this upcast of a trait object");
        };
        // An object a pointer reaches, borrowed again, is the object, as a shared borrow of it is.
        let reborrowed = matches!(operand.ty, Type::TraitObject(_))
            && matches!(ty, Type::Reference { mutable: false, .. });
        let pointed = if reborrowed {
            Some((Pointer::Shared, &operand.ty))
        } else {
            pointer_of(&operand.ty, ty)
        };
        let Some((pointer, pointee)) = pointed else {
            return self.module.unsupported(
                Some(span),
                "an upcast of a trait object held other than right behind a box or a reference",
            );
        };
        let value = self.value(operand, out)?;
        match pointer {
            Pointer::Boxed => {
                let inner =
                    self.supertrait_object(value.member("value"), object, supertraits, span)?;
                Some(SwiftExpression::TypeName(self.ty(ty, span)?).call(vec![inner]))
            }
            Pointer::Shared => self.supertrait_object(value, object, supertraits, span),
            Pointer::Mutable => {
                let base = if mutable_reference_is_object(pointee) {
                    value
                } else {
                    value.member("value")
                };
                let inner = self.supertrait_object(base, object, supertraits, span)?;
                self.unwritten_reference(inner, ty, span, out)
            }
        }
    }
}
