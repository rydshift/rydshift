//! The dereferenced views of option payloads.

use rydshift_ir::call::{Proof, TraitId};
use rydshift_ir::std_item::{StdTrait, StdType};
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use super::{Panics, payload};
use crate::body::Lowering;
use crate::calls::proof_of;
use crate::items::names::method_name;
use crate::swift::{Expression as SwiftExpression, Statement, Type as SwiftType};
use crate::types::{changed_in_place, mutable_reference_is_object, substituted};

impl Lowering<'_, '_> {
    /// `as_deref` of `option`, of `ty`: an option of what its payload dereferences to, as the
    /// payload's `Deref` does. A reference is what it refers to, a `String` its text and a vector
    /// its elements; a box and an `Rc` hold their value; a type of the crate's dereferences
    /// through its own impl, which `proofs` selects, and a type parameter through the witness of
    /// its bound, whose `Target` is what it gives.
    pub(super) fn dereferenced_payload(
        &mut self,
        option: SwiftExpression,
        ty: &Type,
        proofs: &[Proof],
        span: SpanId,
    ) -> Option<SwiftExpression> {
        let refused = |lowering: &Self| {
            lowering
                .module
                .unsupported(Some(span), "`as_deref` of an option of this type")
        };
        let Some(held) = payload(ty) else {
            return refused(self);
        };
        let name = self.fresh("held");
        let bound = SwiftExpression::Name(name.clone());
        let (output, dereferenced, panics) = match held {
            // A shared reference is the value, and a `&mut` of an object of the runtime's the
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
                self.named_ty(&Type::Slice(Box::new(element.clone())), span)?,
                SwiftExpression::Whole(Box::new(bound.member("elements"))),
                Panics::Never,
            ),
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
            Type::Adt(..) => {
                let (target, witness) = self.deref_impl(proofs, span)?;
                let called = deref_call(witness, bound);
                (self.named_ty(&target, span)?, called, Panics::May)
            }
            Type::Parameter(_) => {
                let Some(proof) = proof_of(proofs, StdTrait::Deref) else {
                    self.module.error(
                        span,
                        "rydshift: a method of an option or a result without the impl it calls",
                    );
                    return None;
                };
                let witness = self.module.witness_type(proof, span)?;
                let target = witness.clone().member("Target", Vec::new());
                (target, deref_call(witness, bound), Panics::May)
            }
            Type::Unit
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
            | Type::TraitObject(_)
            | Type::Std(..)
            | Type::Projection { .. }
            | Type::Host(_) => return refused(self),
        };
        let params = vec![(name, self.named_ty(held, span)?)];
        let throws = match panics {
            Panics::Never => None,
            Panics::May => Some(crate::runtime::panics()),
        };
        let mapped = option.member("map").call(vec![SwiftExpression::Closure {
            params,
            throws,
            output,
            body: vec![Statement::Return(Some(dereferenced))],
        }]);
        Some(match panics {
            Panics::Never => mapped,
            Panics::May => mapped.tried(),
        })
    }

    /// The target of the crate's `Deref` impl among `proofs`, at the proof's types, and the
    /// impl's witness.
    fn deref_impl(&self, proofs: &[Proof], span: SpanId) -> Option<(Type, SwiftType)> {
        let Some(proof) = proof_of(proofs, StdTrait::Deref) else {
            self.module.error(
                span,
                "rydshift: a method of an option or a result without the impl it calls",
            );
            return None;
        };
        let ProofSource::Local(symbol) = &proof.source else {
            return self
                .module
                .unsupported(Some(span), "`as_deref` of an option of this type");
        };
        let unavailable = "rydshift: the selected `Deref` impl is unavailable";
        let Some(implementation) = self.module.context.index.implementation(*symbol) else {
            self.module.error(span, unavailable);
            return None;
        };
        let Some(target) = implementation
            .associated_types
            .iter()
            .find(|associated| associated.id == AssociatedTypeId::Std(StdAssociatedType::Target))
        else {
            self.module.error(span, unavailable);
            return None;
        };
        let target = substituted(
            &target.ty,
            &implementation.generics.params,
            &proof.type_arguments,
        );
        Some((target, self.module.witness_type(proof, span)?))
    }

    /// `as_deref_mut` of `option`, a `&mut` of an option of `ty`: an option of a `&mut` of
    /// what the box it holds holds, which is the object where that is one of the runtime's, or
    /// of the elements of the vector it holds. A box and a vector are objects, so a write through
    /// one reaches the option's.
    pub(super) fn mutably_dereferenced_payload(
        &mut self,
        option: SwiftExpression,
        ty: &Type,
        span: SpanId,
    ) -> Option<SwiftExpression> {
        let refused = |lowering: &Self| {
            lowering
                .module
                .unsupported(Some(span), "`as_deref_mut` of an option of this type")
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
        let name = self.fresh("held");
        let bound = SwiftExpression::Name(name.clone());
        let (target, lent) = match held {
            Type::Std(StdType::Vec, elements) if let Some(element) = elements.first() => (
                Type::Slice(Box::new(element.clone())),
                self.mutable_slice(bound, held, span)?,
            ),
            Type::Std(StdType::Box, parts)
                if let Some(inner) = parts.first()
                    && !matches!(inner, Type::Function { .. }) =>
            {
                let contents = bound.member("value");
                let lent = if mutable_reference_is_object(inner) {
                    contents
                } else {
                    self.place_reference(contents, inner, span)?
                };
                (inner.clone(), lent)
            }
            Type::Unit
            | Type::Never
            | Type::Bool
            | Type::Char
            | Type::Str
            | Type::Int(_)
            | Type::Float(_)
            | Type::Reference { .. }
            | Type::Tuple(_)
            | Type::Array { .. }
            | Type::Slice(_)
            | Type::Function { .. }
            | Type::TraitObject(_)
            | Type::Adt(..)
            | Type::Std(..)
            | Type::Parameter(_)
            | Type::Projection { .. }
            | Type::Host(_) => return refused(self),
        };
        let params = vec![(name, self.named_ty(held, span)?)];
        let output = self.named_ty(
            &Type::Reference {
                mutable: true,
                pointee: Box::new(target),
            },
            span,
        )?;
        // The option is read through the `MutRef` a `&mut` of it is.
        Some(
            option
                .member("value")
                .member("map")
                .call(vec![SwiftExpression::Closure {
                    params,
                    throws: None,
                    output,
                    body: vec![Statement::Return(Some(lent))],
                }]),
        )
    }
}

/// `Deref::deref` of `value` by `witness`, the impl's or a bound's.
fn deref_call(witness: SwiftType, value: SwiftExpression) -> SwiftExpression {
    SwiftExpression::TypeName(witness)
        .member(&method_name("deref", TraitId::Std(StdTrait::Deref)))
        .call(vec![value])
        .tried()
}
