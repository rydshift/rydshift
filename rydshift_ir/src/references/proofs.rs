//! What a proof names: the impl it selects, and the impls its nested proofs select.

use std::collections::HashSet;

use super::References;
use crate::call::{Proof, ProofSource};

pub fn proofs_symbols(proofs: &[Proof], symbols: &mut dyn References) {
    for proof in proofs {
        proof_symbols(proof, symbols);
    }
}

pub(super) fn proof_symbols(proof: &Proof, symbols: &mut dyn References) {
    named(proof, symbols, &mut HashSet::new());
}

/// What `proof` names past the proofs `met` holds the places of: a proof met again inside the
/// proofs of other bounds is the same proof, which names what it names once.
fn named(proof: &Proof, symbols: &mut dyn References, met: &mut HashSet<usize>) {
    if !met.insert(proof.place()) {
        return;
    }
    match &proof.source {
        ProofSource::Local(symbol) => {
            symbols.selected(proof, *symbol);
        }
        ProofSource::AssociatedTypeBound { source, own, .. } => {
            named(source, symbols, met);
            for proof in own.iter().flatten() {
                named(proof, symbols, met);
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
        named(nested, symbols, met);
    }
}
