//! What a proof names: the impl it selects, and the impls its nested proofs select.

use super::References;
use crate::call::{Proof, ProofSource};

pub fn proofs_symbols(proofs: &[Proof], symbols: &mut dyn References) {
    for proof in proofs {
        proof_symbols(proof, symbols);
    }
}

pub(super) fn proof_symbols(proof: &Proof, symbols: &mut dyn References) {
    match &proof.source {
        ProofSource::Local(symbol) => {
            symbols.symbol(*symbol);
        }
        ProofSource::AssociatedTypeBound { source, own, .. } => {
            proof_symbols(source, symbols);
            for proof in own.iter().flatten() {
                proof_symbols(proof, symbols);
            }
        }
        ProofSource::Standard
        | ProofSource::Builtin
        | ProofSource::Platform
        | ProofSource::EnclosingBound { .. }
        | ProofSource::Vtable { .. }
        | ProofSource::TypeName(_)
        | ProofSource::HandedTypeName(_)
        | ProofSource::TypeIdentity(_)
        | ProofSource::OpaqueZip
        | ProofSource::HandedTypeIdentity(_) => {}
    }
    for nested in proof.nested.iter().chain(&proof.supertraits) {
        proof_symbols(nested, symbols);
    }
}
