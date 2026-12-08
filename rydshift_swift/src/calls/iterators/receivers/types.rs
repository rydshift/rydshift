//! Iterator item types and capability proofs used while wrapping a receiver.

use rydshift_ir::call::{Proof, ProofSource, TraitId};
use rydshift_ir::std_item::proc_macro::ProcMacroType;
use rydshift_ir::std_item::{StdTrait, StdType};
use rydshift_ir::types::{AssociatedTypeId, StdAssociatedType, Ty, Type, Tys};

use crate::types::iterators::yielded;

pub(super) fn iterator_proof<'proof>(proofs: &'proof [Proof], ty: &Type) -> Option<&'proof Proof> {
    vtable_iterator_proof(proofs).or_else(|| trait_proof(proofs, StdTrait::Iterator, ty))
}

fn vtable_iterator_proof(proofs: &[Proof]) -> Option<&Proof> {
    proofs.iter().find_map(|proof| {
        if proof.trait_ref.trait_id == TraitId::Std(StdTrait::Iterator)
            && matches!(proof.source, ProofSource::Vtable { .. })
        {
            Some(proof)
        } else {
            vtable_iterator_proof(&proof.supertraits)
                .or_else(|| vtable_iterator_proof(&proof.nested))
        }
    })
}

pub(super) fn has_vtable_proof(proofs: &[Proof]) -> bool {
    proofs.iter().any(|proof| {
        matches!(proof.source, ProofSource::Vtable { .. })
            || has_vtable_proof(&proof.supertraits)
            || has_vtable_proof(&proof.nested)
    })
}

/// The proof among `proofs`, or nested in one, that `ty` implements `trait_id`; a vtable's
/// proof is of the object it stands for.
pub(crate) fn trait_proof<'proof>(
    proofs: &'proof [Proof],
    trait_id: StdTrait,
    ty: &Type,
) -> Option<&'proof Proof> {
    proofs.iter().find_map(|proof| {
        if proof.trait_ref.trait_id == TraitId::Std(trait_id)
            && (proof.trait_ref.self_ty == *ty
                || matches!(proof.source, ProofSource::Vtable { .. }))
        {
            Some(proof)
        } else {
            trait_proof(&proof.supertraits, trait_id, ty)
                .or_else(|| trait_proof(&proof.nested, trait_id, ty))
        }
    })
}

/// The proof that `ty` implements `trait_id` for `argument`, including a proof nested in a
/// method's other bounds.
pub(crate) fn trait_proof_for<'proof>(
    proofs: &'proof [Proof],
    trait_id: StdTrait,
    ty: &Type,
    argument: &Type,
) -> Option<&'proof Proof> {
    proofs.iter().find_map(|proof| {
        if proof.trait_ref.trait_id == TraitId::Std(trait_id)
            && proof.trait_ref.self_ty == *ty
            && proof.trait_ref.types().next() == Some(argument)
        {
            Some(proof)
        } else {
            trait_proof_for(&proof.nested, trait_id, ty, argument)
        }
    })
}

/// What `iterable` yields after its selected `IntoIterator` conversion.
pub(crate) fn iterable_item(iterable: &Type) -> Option<Type> {
    if let Some(item) = yielded(iterable.peel_references()) {
        return Some(item);
    }
    let (mutable, held) = if let Type::Reference { mutable, pointee } = iterable {
        (Some(*mutable), pointee.as_ref())
    } else {
        (None, iterable)
    };
    // A stream is iterated as its trees.
    if ProcMacroType::of(held) == Some(ProcMacroType::TokenStream) {
        return Some(Type::Std(
            StdType::ProcMacro(ProcMacroType::TokenTree),
            Tys::new(Vec::new()),
        ));
    }
    let element = if let Type::Std(StdType::Vec | StdType::Option, parts) = held {
        parts.first()?
    } else if let Type::Array { element, .. } | Type::Slice(element) = held {
        element.as_ref()
    } else {
        return None;
    };
    Some(match mutable {
        Some(mutable) => Type::Reference {
            mutable,
            pointee: Ty::new(element.clone()),
        },
        None => element.clone(),
    })
}

/// What the iterator a bound proves `proof` of gives, as its `Item` projection.
pub(super) fn bound_item(proof: &Proof) -> Type {
    let trait_ref = if let Type::Projection {
        trait_ref: made,
        associated: AssociatedTypeId::Std(StdAssociatedType::IntoIter),
    } = &proof.trait_ref.self_ty
        && made.trait_id == TraitId::Std(StdTrait::IntoIterator)
    {
        made.as_ref().clone()
    } else {
        proof.trait_ref.clone()
    };
    Type::Projection {
        trait_ref: Box::new(trait_ref),
        associated: AssociatedTypeId::Std(StdAssociatedType::Item),
    }
}
