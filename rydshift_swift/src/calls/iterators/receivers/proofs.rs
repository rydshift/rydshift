//! Iterator proofs selected through bounds and trait-object vtables.

use rydshift_ir::call::{Proof, ProofSource, TraitId};
use rydshift_ir::std_item::StdTrait;
use rydshift_ir::types::Type;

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
