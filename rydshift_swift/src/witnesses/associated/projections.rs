//! The Swift type of a projection of an associated type, and the witness of the impl that proves it.

use super::super::places::LENT;
use super::{associated_bound_member, bound_member, supertrait_position};
use crate::SwiftCodegen;
use crate::items::traits::erased_associated::erased_value;
use crate::swift::Type as SwiftType;
use rydshift_ir::call::TraitId;
use rydshift_ir::generics::TraitRef;
use rydshift_ir::std_item::StdTrait;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::{AssociatedTypeId, StdAssociatedType, Type};

/// Whether the witness of `bound` lends a `&mut` of `pointee`, what its supertrait reaches, in a
/// form of its own (`LENT`).
pub(crate) fn lends(bound: &TraitRef, pointee: &Type) -> bool {
    let Type::Projection {
        trait_ref,
        associated,
    } = pointee
    else {
        return false;
    };
    let mutable_trait = match (trait_ref.trait_id, associated) {
        (TraitId::Std(StdTrait::Deref), AssociatedTypeId::Std(StdAssociatedType::Target)) => {
            StdTrait::DerefMut
        }
        (TraitId::Std(StdTrait::Index), AssociatedTypeId::Std(StdAssociatedType::Output)) => {
            StdTrait::IndexMut
        }
        // What an index reaches lent is the same impl's.
        (TraitId::Std(StdTrait::SliceIndex), AssociatedTypeId::Std(StdAssociatedType::Output)) => {
            StdTrait::SliceIndex
        }
        _ => return false,
    };
    bound.trait_id == TraitId::Std(mutable_trait)
        && bound.self_ty == trait_ref.self_ty
        && bound.arguments == trait_ref.arguments
}

impl<'ir> SwiftCodegen<'ir> {
    /// The concrete type an equality in the current generic scope fixes `projection` to.
    pub(crate) fn pinned_projection(&self, projection: &Type) -> Option<Type> {
        self.pinned
            .borrow()
            .iter()
            .find(|equality| equality.projection == *projection)
            .map(|equality| equality.value.clone())
    }

    /// The Swift type of the associated type `associated` of `trait_ref`: its witness's.
    pub(crate) fn projection_type(
        &self,
        trait_ref: &TraitRef,
        associated: &AssociatedTypeId,
        span: Option<SpanId>,
    ) -> Option<SwiftType> {
        if trait_ref.trait_id == TraitId::Std(StdTrait::BuildHasher)
            && *associated == AssociatedTypeId::Std(StdAssociatedType::Hasher)
        {
            return Some(
                self.projected_witness(trait_ref, span)?
                    .member("Hashing", Vec::new())
                    .member("Value", Vec::new()),
            );
        }
        let Some(name) = self.associated_name(associated) else {
            self.error_at(
                span,
                "rydshift: a projection names no associated type of its trait",
            );
            return None;
        };
        // An associated type of a bound of such a type the bound leaves open is held as `Any`
        // too, which holds the impl's: one it fixes is what rustc reads it as.
        if self.erased_member(trait_ref) {
            return Some(erased_value());
        }
        // A Swift protocol declares no associated type generic over parameters of its own:
        // generic code holds a value of one as `Any`, which the impl's witness gives the glue and
        // the witnesses of.
        if let Some((_, trait_only, _)) = self.erased_projection(trait_ref, associated) {
            if self.bound_projected_witness(&trait_only).is_some() {
                return Some(erased_value());
            }
            self.error_at(
                span,
                "rydshift: an associated type generic over parameters of its own, of a type neither a bound in scope nor a call proves",
            );
            return None;
        }
        // What conforms for a type no bound in scope proves is its own impl's.
        if *associated == AssociatedTypeId::Std(StdAssociatedType::Content)
            && self.bound_projected_witness(trait_ref).is_none()
            && let TraitId::User(trait_id) = trait_ref.trait_id
        {
            return self.content_type(trait_id, &trait_ref.self_ty, span);
        }
        // One of a type no bound in scope proves, which a call instantiates, is what the type
        // gives, where that is known.
        if self.bound_projected_witness(trait_ref).is_none()
            && let Some(known) = self.known_projection(&Type::Projection {
                trait_ref: Box::new(trait_ref.clone()),
                associated: associated.clone(),
            })
        {
            return self.swift_type(&known, span);
        }
        Some(
            self.projected_witness(trait_ref, span)?
                .member(&name, Vec::new()),
        )
    }

    /// The representation a `DerefMut` or `IndexMut` witness lends for a mutable borrow of its
    /// supertrait's associated target. This remains known through `Lent` when no equality fixes
    /// the target to a concrete Rust type.
    pub(crate) fn lent_projection_type(&self, pointee: &Type) -> Option<SwiftType> {
        let index = self
            .bounds
            .borrow()
            .iter()
            .find_map(|(index, bound)| lends(bound, pointee).then_some(*index))?;
        Some(self.bound_witness(index).member(LENT, Vec::new()))
    }

    /// The witness of the impl that proves `trait_ref`: a bound in scope, or one an associated
    /// type of the trait of a bound in scope is declared with.
    pub(in crate::witnesses) fn projected_witness(
        &self,
        trait_ref: &TraitRef,
        span: Option<SpanId>,
    ) -> Option<SwiftType> {
        match self.bound_projected_witness(trait_ref) {
            Some(witness) => Some(witness),
            None => {
                self.error_at(
                    span,
                    "rydshift: a projection has no proof among the item's bounds",
                );
                None
            }
        }
    }

    /// The witness in scope that proves `trait_ref`, for a generated associated-type glue.
    pub(crate) fn projection_witness_type(
        &self,
        trait_ref: &TraitRef,
        span: SpanId,
    ) -> Option<SwiftType> {
        self.projected_witness(trait_ref, Some(span))
    }

    /// The associated type `projection` names, where a bound in scope proves its trait: none
    /// where none does.
    pub(crate) fn proven_projection_type(&self, projection: &Type) -> Option<SwiftType> {
        let Type::Projection {
            trait_ref,
            associated,
        } = projection
        else {
            return None;
        };
        let name = self.associated_name(associated)?;
        Some(
            self.bound_projected_witness(trait_ref)?
                .member(&name, Vec::new()),
        )
    }

    /// The same, where a bound in scope proves `trait_ref`.
    pub(crate) fn bound_projected_witness(&self, trait_ref: &TraitRef) -> Option<SwiftType> {
        // A bound of an associated type of the trait object being declared is the protocol's.
        if let Some((_, witness)) = self
            .object_member_witnesses
            .borrow()
            .iter()
            .find(|(bound, _)| bound == trait_ref)
        {
            return Some(witness.clone());
        }
        let index = self
            .bounds
            .borrow()
            .iter()
            .find_map(|(index, bound)| (bound == trait_ref).then_some(*index));
        if let Some(index) = index {
            return Some(self.bound_witness(index));
        }
        // A bound by `DoubleEndedIterator` proves its type an iterator through a bound of its own.
        let refined = self.bounds.borrow().iter().find_map(|(index, bound)| {
            let position = supertrait_position(bound.trait_id, trait_ref.trait_id)?;
            (bound.self_ty == trait_ref.self_ty).then_some((*index, position))
        });
        if let Some((index, position)) = refined {
            return Some(
                self.bound_witness(index)
                    .member(&bound_member(position), Vec::new()),
            );
        }
        // A user trait's protocol names the witness of each witnessed supertrait as a bound.
        for (index, bound) in self.bounds.borrow().iter() {
            if let Some(witness) = self.user_supertrait_witness(
                bound,
                trait_ref,
                self.bound_witness(*index),
                &mut Vec::new(),
            ) {
                return Some(witness);
            }
        }
        // What `into_iter` makes is an iterator by the impl the `IntoIterator` witness names.
        if trait_ref.trait_id == TraitId::Std(StdTrait::Iterator)
            && let Type::Projection {
                trait_ref: made,
                associated: AssociatedTypeId::Std(StdAssociatedType::IntoIter),
            } = &trait_ref.self_ty
            && made.trait_id == TraitId::Std(StdTrait::IntoIterator)
        {
            return Some(self.bound_projected_witness(made)?.member(
                &associated_bound_member(StdAssociatedType::IntoIter.as_str(), 0),
                Vec::new(),
            ));
        }
        // What a residual's family goes on with is a `Try` by the impl the `Residual` witness
        // names.
        if trait_ref.trait_id == TraitId::Std(StdTrait::Try)
            && let Type::Projection {
                trait_ref: made,
                associated: AssociatedTypeId::Std(StdAssociatedType::TryType),
            } = &trait_ref.self_ty
            && made.trait_id == TraitId::Std(StdTrait::Residual)
        {
            return Some(self.bound_projected_witness(made)?.member(
                &associated_bound_member(StdAssociatedType::TryType.as_str(), 0),
                Vec::new(),
            ));
        }
        // The bound of a type generic over parameters of its own is the enum its witness's
        // requirement gives at the arguments a projection gives it, which the proof the body holds
        // of it names.
        if self.erased_member(trait_ref) {
            let proven = self
                .erased_proofs
                .borrow()
                .iter()
                .find(|(proof, _)| proof.trait_ref == *trait_ref)
                .cloned();
            let (proof, span) = proven?;
            return self.witness_type(&proof, span);
        }
        if let Type::Projection {
            trait_ref: inner,
            associated,
        } = &trait_ref.self_ty
            && let Some(declaration) = self.associated_declaration(inner.trait_id, associated)
            && let Some(position) = declaration.bounds.iter().position(|bound| {
                bound.trait_id == trait_ref.trait_id && bound.arguments == trait_ref.arguments
            })
            && let Some(name) = self.associated_name(associated)
        {
            return Some(
                self.bound_projected_witness(inner)?
                    .member(&associated_bound_member(&name, position), Vec::new()),
            );
        }
        None
    }
}
