//! `as_deref` and `as_deref_mut` of an option: what its payload dereferences to.

use rydshift_ir::call::{Proof, TraitId};
use rydshift_ir::std_item::{StdTrait, StdType};
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::{Ty, Type};

use super::{Panics, deref_call, payload};
use crate::body::Lowering;
use crate::body::addressed_references::unplaced_slice;
use crate::calls::proof_of;
use crate::runtime::Runtime;
use crate::swift::{Expression, Statement};
use crate::types::mutable_reference_is_object;

/// What a pin holds, which Swift holds as the pinned pointer itself.
fn unpinned(held: &Type) -> &Type {
    if let Type::Std(StdType::Pin, pinned) = held {
        pinned.first().unwrap_or(held)
    } else {
        held
    }
}

/// Whether a value of `ty` is a guard of the runtime's, which lends the value it guards.
fn guard(ty: &Type) -> bool {
    matches!(
        ty,
        Type::Std(
            StdType::Ref
                | StdType::RefMut
                | StdType::MutexGuard
                | StdType::RwLockReadGuard
                | StdType::RwLockWriteGuard
                | StdType::PeekMut,
            _
        )
    )
}

impl<'ir> Lowering<'ir, '_> {
    /// `as_deref` of `option`, of `ty`, giving an option of `output`: an option of what its
    /// payload dereferences to, as the payload's `Deref` does. A reference is what it refers to,
    /// a `String` its text and a vector its elements; a box, an `Rc` and a guard hold their
    /// value; a `Cow` borrows by the `ToOwned` of what it borrows, and any other payload
    /// dereferences through the impl its proof selects.
    pub(super) fn dereferenced_payload(
        &mut self,
        option: Expression,
        ty: &Type,
        output: &Type,
        proofs: &[Proof],
        span: SpanId,
    ) -> Option<Expression> {
        // `as_deref` is of an option or a result whose payload has `Deref`, and gives one of a
        // shared borrow of what it dereferences to.
        let refused = |lowering: &Self| {
            lowering.module.error(
                span,
                "rydshift: `as_deref` of what is no option or result whose payload has `Deref`",
            );
            None
        };
        let Some(held) = payload(ty) else {
            return refused(self);
        };
        let held = unpinned(held);
        let name = self.fresh("held");
        let bound = Expression::Name(name.clone());
        let (target, dereferenced, panics) = match held {
            // A shared reference is the value, and a `&mut` that is the runtime's object the
            // object, either of which is what a shared one of it is.
            Type::Reference { mutable: false, .. } => return Some(option),
            Type::Reference {
                mutable: true,
                pointee,
            } if mutable_reference_is_object(pointee) => return Some(option),
            Type::Reference {
                mutable: true,
                pointee,
            } => (
                self.named_ty(pointee, span)?,
                bound.member("value"),
                Panics::Never,
            ),
            Type::Std(StdType::String, _) => (
                self.named_ty(&Type::Str, span)?,
                bound.member("str"),
                Panics::Never,
            ),
            Type::Std(StdType::Vec, elements) if let Some(element) = elements.first() => (
                self.named_ty(&Type::Slice(Ty::new(element.clone())), span)?,
                Expression::Whole(Box::new(bound.member("elements"))),
                Panics::Never,
            ),
            Type::Std(_, parts)
                if guard(held)
                    && let Some(inner) = parts.first() =>
            {
                (
                    self.named_ty(inner, span)?,
                    bound.member("value"),
                    Panics::Never,
                )
            }
            // A box of a function is the function's `Owning`, which holds no `value`.
            Type::Std(StdType::Box | StdType::Rc, parts)
                if let Some(inner) = parts.first()
                    && self.module.callable_signature(inner).is_none() =>
            {
                (
                    self.named_ty(inner, span)?,
                    bound.member("value"),
                    Panics::Never,
                )
            }
            Type::Std(StdType::Cow, parts) if let Some(borrowed) = parts.first() => {
                let owning = proof_of(proofs, StdTrait::Deref).and_then(|deref| {
                    deref
                        .nested
                        .iter()
                        .find(|nested| nested.trait_ref.trait_id == TraitId::Std(StdTrait::ToOwned))
                });
                let Some(owning) = owning else {
                    self.module.error(
                        span,
                        "rydshift: a method of `Cow` without the `ToOwned` it owns by",
                    );
                    return None;
                };
                (
                    self.named_ty(borrowed, span)?,
                    self.module.cow_value(bound, owning, span)?,
                    Panics::May,
                )
            }
            // Through the impl the proof selects: the crate's, a bound's or the standard
            // library's, to the target the call gives a reference to.
            Type::Adt(..)
            | Type::Std(..)
            | Type::Parameter(_)
            | Type::Projection { .. }
            | Type::Host(_) => {
                let Some(proof) = proof_of(proofs, StdTrait::Deref) else {
                    self.module.error(
                        span,
                        "rydshift: a method of an option or a result without the impl it calls",
                    );
                    return None;
                };
                let witness = self.module.witness_type(proof, span)?;
                let Some(Type::Reference {
                    mutable: false,
                    pointee: target,
                }) = payload(output)
                else {
                    return refused(self);
                };
                (
                    self.named_ty(target, span)?,
                    deref_call(witness, bound),
                    Panics::May,
                )
            }
            Type::Unit
            | Type::RawPointer { .. }
            | Type::Never
            | Type::Bool
            | Type::Char
            | Type::Str
            | Type::Int(_)
            | Type::Float(_)
            | Type::Tuple(_)
            | Type::Array { .. }
            | Type::Slice(_)
            | Type::Function { .. }
            | Type::TraitObject(_) => return refused(self),
        };
        // A reference the crate keeps the place of is where the payload lends it.
        let (target, dereferenced) = match payload(output) {
            Some(given) if self.module.held_reference(given) => (
                self.ty(given, span)?,
                self.placed_target(
                    Expression::Name(name.clone()),
                    held,
                    given,
                    dereferenced,
                    span,
                ),
            ),
            Some(_) | None => (target, dereferenced),
        };
        let params = vec![(name, self.named_ty(held, span)?)];
        let throws = match panics {
            Panics::Never => None,
            Panics::May => Some(crate::runtime::thrown::panics()),
        };
        let mapped = option.member("map").call(vec![Expression::Closure {
            params,
            throws,
            output: target,
            body: vec![Statement::Return(Some(dereferenced))],
        }]);
        Some(match panics {
            Panics::Never => mapped,
            Panics::May => mapped.tried(),
        })
    }

    /// The place `payload`, of `held`, dereferences to, of `given`, a shared reference the crate keeps
    /// the place of, and `value` what is there: a guard's own, a box's, and a vector's window.
    /// What any other lends has no place Swift names.
    fn placed_target(
        &self,
        payload: Expression,
        held: &Type,
        given: &Type,
        value: Expression,
        span: SpanId,
    ) -> Expression {
        let raw = |name: &str| Runtime::RawPointers.value().member(name);
        if guard(held) {
            return payload.member("placed");
        }
        match held {
            Type::Std(StdType::Vec, _) => {
                Runtime::MutSlice.value().call_labelled("vector", payload)
            }
            Type::Std(StdType::Box, _) => {
                let lying = raw("placeAddress").call_labelled("ofBox", payload);
                raw("fixed")
                    .call(vec![value])
                    .member("placed")
                    .call_labelled("at", lying)
            }
            _ => {
                if let Type::Reference { pointee, .. } = given {
                    self.unplaced(pointee, span);
                }
                if matches!(given, Type::Reference { pointee, .. } if matches!(**pointee, Type::Slice(_)))
                {
                    unplaced_slice(value)
                } else {
                    raw("fixed").call(vec![value])
                }
            }
        }
    }

    /// `as_deref_mut` of `option`, a `&mut` of an option of `ty`, giving `output`: an option of
    /// a `&mut` of the text a `String` holds, the elements a vector holds, or what a box or a
    /// guard holds, each of which a write through reaches the option's; any other payload lends
    /// through the `DerefMut` its proof selects.
    pub(super) fn mutably_dereferenced_payload(
        &mut self,
        option: Expression,
        ty: &Type,
        output: &Type,
        proofs: &[Proof],
        span: SpanId,
    ) -> Option<Expression> {
        // `as_deref_mut` takes a `&mut` of the option, whose payload a `DerefMut` lends from.
        let refused = |lowering: &Self| {
            lowering.module.error(
                span,
                "rydshift: `as_deref_mut` of what is no `&mut` of an option whose payload has `DerefMut`",
            );
            None
        };
        let Type::Reference {
            mutable: true,
            pointee,
        } = ty
        else {
            return refused(self);
        };
        let Some(held) = payload(pointee) else {
            return refused(self);
        };
        let held = unpinned(held);
        let name = self.fresh("held");
        let bound = Expression::Name(name.clone());
        let (target, lent) = match held {
            Type::Std(StdType::String, _) => (Type::Str, bound.member("lentStr").call(Vec::new())),
            Type::Std(StdType::Vec, elements) if let Some(element) = elements.first() => (
                Type::Slice(Ty::new(element.clone())),
                self.mutable_slice(bound, held, span)?,
            ),
            Type::Std(StdType::Box, parts)
                if let Some(inner) = parts.first()
                    && !matches!(inner, Type::Function { .. }) =>
            {
                (inner.clone(), self.lent_value(bound, inner, span)?)
            }
            Type::Std(_, parts)
                if guard(held)
                    && let Some(inner) = parts.first() =>
            {
                (inner.clone(), self.lent_value(bound, inner, span)?)
            }
            // A `&mut` lends what it refers to again.
            Type::Reference {
                mutable: true,
                pointee,
            } => (pointee.as_ref().clone(), bound),
            Type::Adt(..)
            | Type::Std(..)
            | Type::Parameter(_)
            | Type::Projection { .. }
            | Type::Host(_) => {
                return self.mutably_dereferenced_by_impl(option, held, output, proofs, span);
            }
            Type::Unit
            | Type::RawPointer { .. }
            | Type::Never
            | Type::Bool
            | Type::Char
            | Type::Str
            | Type::Int(_)
            | Type::Float(_)
            | Type::Reference { mutable: false, .. }
            | Type::Tuple(_)
            | Type::Array { .. }
            | Type::Slice(_)
            | Type::Function { .. }
            | Type::TraitObject(_) => return refused(self),
        };
        let params = vec![(name, self.named_ty(held, span)?)];
        let output = self.named_ty(
            &Type::Reference {
                mutable: true,
                pointee: Ty::new(target),
            },
            span,
        )?;
        // The option is read through the `MutRef` a `&mut` of it is.
        Some(
            option
                .member("value")
                .member("map")
                .call(vec![Expression::Closure {
                    params,
                    throws: None,
                    output,
                    body: vec![Statement::Return(Some(lent))],
                }]),
        )
    }

    /// A `&mut` of the `value` that `holder`, a box or a guard of `inner`, holds: the object
    /// where a `&mut` of one is the object, and a `MutRef` of the place otherwise.
    fn lent_value(&mut self, holder: Expression, inner: &Type, span: SpanId) -> Option<Expression> {
        let contents = holder.member("value");
        if mutable_reference_is_object(inner) {
            Some(contents)
        } else {
            self.place_reference(contents, inner, span)
        }
    }

    /// `as_deref_mut` of `option` whose payload, of `held`, lends through the `DerefMut` impl
    /// among `proofs`, to the `&mut` an option of which is `output`.
    fn mutably_dereferenced_by_impl(
        &mut self,
        option: Expression,
        held: &Type,
        output: &Type,
        proofs: &[Proof],
        span: SpanId,
    ) -> Option<Expression> {
        let Some(proof) = proof_of(proofs, StdTrait::DerefMut) else {
            self.module.error(
                span,
                "rydshift: `Option::as_deref_mut` without its `DerefMut` impl",
            );
            return None;
        };
        let Some(lent_ty @ Type::Reference { mutable: true, .. }) = payload(output) else {
            self.module.error(
                span,
                "rydshift: `Option::as_deref_mut` giving an option of no `&mut`",
            );
            return None;
        };
        let name = self.fresh("held");
        let witness = self.module.witness_type(proof, span)?;
        let lent = Expression::TypeName(witness)
            .member("derefMut")
            .call(vec![Expression::Name(name.clone())])
            .tried();
        let lent = self.module.lent_by_bound(lent, proof, span)?;
        Some(
            option
                .member("mapPayload")
                .call(vec![Expression::Closure {
                    params: vec![(name, Runtime::MutRef.ty(vec![self.named_ty(held, span)?]))],
                    throws: Some(crate::runtime::thrown::panics()),
                    output: self.named_ty(lent_ty, span)?,
                    body: vec![Statement::Return(Some(lent))],
                }])
                .tried(),
        )
    }
}
