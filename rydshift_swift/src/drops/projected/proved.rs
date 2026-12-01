//! The glue of what the impl a proof selects gives.

use rydshift_ir::call::supertraits::SupertraitStep;
use rydshift_ir::call::{Proof, ProofSource, TraitId};
use rydshift_ir::std_item::StdTrait;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::StdAssociatedType;

use crate::SwiftCodegen;
use crate::runtime::Runtime;
use crate::swift::Type as SwiftType;

/// Whether `proof` is of a bound an associated type of a trait of the crate's declares, whose
/// supertraits' impls the trait's witness has.
pub(super) fn declared_by_user(proof: &Proof) -> bool {
    matches!(
        &proof.source,
        ProofSource::AssociatedTypeBound { source, .. }
            if matches!(source.trait_ref.trait_id, TraitId::User(_))
    )
}

impl SwiftCodegen<'_> {
    /// The glue type of what the impl `proof` selects gives.
    pub(crate) fn given_glue(
        &self,
        proof: &Proof,
        associated: StdAssociatedType,
        span: SpanId,
    ) -> Option<SwiftType> {
        self.stepped_glue(proof, &[], associated, span)
    }

    /// The same of the supertrait `steps` reach from a bound an associated type declares.
    pub(super) fn stepped_glue(
        &self,
        proof: &Proof,
        steps: &[SupertraitStep],
        associated: StdAssociatedType,
        span: SpanId,
    ) -> Option<SwiftType> {
        // The selected witness, rather than the IR's general iterator shape, determines the
        // concrete iterator made by a standard `IntoIterator` impl.
        if matches!(proof.source, ProofSource::Standard | ProofSource::Builtin)
            && proof.trait_ref.trait_id == TraitId::Std(StdTrait::IntoIterator)
            && associated == StdAssociatedType::IntoIter
        {
            return Some(Runtime::IntoIteratorGlue.ty(vec![self.witness_type(proof, span)?]));
        }
        // This code's own bound: the glue type it was handed for it.
        if let ProofSource::EnclosingBound { .. } = &proof.source {
            return self.enclosing_glue(&proof.trait_ref, associated, span);
        }
        if let ProofSource::AssociatedTypeBound {
            source,
            associated: source_associated,
            bound_index,
            supertraits,
            ..
        } = &proof.source
            && matches!(source.trait_ref.trait_id, TraitId::User(_))
        {
            return self.associated_projection_glue_type(
                source,
                source_associated,
                *bound_index,
                &[supertraits, steps].concat(),
                associated,
                span,
            );
        }
        let given = self.given_type(proof, associated, span)?;
        self.drop_glue_type(&given, span)
    }
}
