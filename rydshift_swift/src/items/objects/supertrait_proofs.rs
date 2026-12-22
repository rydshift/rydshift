//! The proof of the impl of a supertrait a trait object's impl stands on.

use rydshift_ir::call::supertraits::SupertraitStep;
use rydshift_ir::call::{Proof, ProofSource};
use rydshift_ir::generics::TraitRef;
use rydshift_ir::symbol::SpanId;

use crate::body::Lowering;

impl Lowering<'_, '_> {
    /// The proof of the impl of the supertrait `step` is to that `proof`'s impl stands on: one the
    /// impl's proof carries, or, of a bound, the bound's own, one step further up its supertraits.
    pub(super) fn supertrait_proof(
        &self,
        proof: &Proof,
        step: SupertraitStep,
        span: SpanId,
    ) -> Option<Proof> {
        if let Some(found) = step.proof_of(&proof.supertraits) {
            return Some(found.clone());
        }
        let stepped = |steps: &[SupertraitStep]| {
            steps
                .iter()
                .copied()
                .chain(std::iter::once(step))
                .collect::<Vec<_>>()
        };
        let source = match &proof.source {
            ProofSource::EnclosingBound { index, supertraits } => ProofSource::EnclosingBound {
                index: *index,
                supertraits: stepped(supertraits),
            },
            ProofSource::AssociatedTypeBound {
                source,
                associated,
                bound_index,
                supertraits,
                own,
                constants,
                layouts,
            } => ProofSource::AssociatedTypeBound {
                source: source.clone(),
                associated: associated.clone(),
                bound_index: *bound_index,
                supertraits: stepped(supertraits),
                own: own.clone(),
                constants: constants.clone(),
                layouts: *layouts,
            },
            ProofSource::Vtable {
                supertraits,
                reached,
            } => ProofSource::Vtable {
                supertraits: stepped(supertraits),
                reached: *reached,
            },
            ProofSource::Local(_)
            | ProofSource::Standard
            | ProofSource::Builtin
            | ProofSource::TypeName(_)
            | ProofSource::HandedTypeName(_)
            | ProofSource::TypeIdentity(_)
            | ProofSource::Platform
            | ProofSource::OpaqueZip
            | ProofSource::HandedTypeIdentity(_) => {
                self.module.error(
                    span,
                    "rydshift: a trait object without the impl of a supertrait of its trait",
                );
                return None;
            }
        };
        let mut inherited = Proof::standard(
            TraitRef {
                trait_id: step.trait_id,
                self_ty: proof.trait_ref.self_ty.clone(),
                arguments: Vec::new(),
            },
            Vec::new(),
        );
        inherited.source = source;
        Some(inherited)
    }
}
