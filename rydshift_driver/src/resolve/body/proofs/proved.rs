//! The proofs a context has made, each by what it is made of, and which of them carry the proofs
//! of their members and objects.

use rustc_hir::def_id::DefId;
use rustc_middle::ty::TraitRef as RustTraitRef;
use rustc_span::Span;
use rydshift_ir::call::Proof;

use super::ProofCx;
use crate::resolve::layouts::ProvedAssociated;

/// What a proof is made of besides the context's environment and owner, which are its own.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub(super) struct ProvedKey<'tcx> {
    selected: RustTraitRef<'tcx>,
    span: Span,
    /// How deep the proofs of members' bounds nest where it is made.
    members: usize,
    /// Whether a value is being constructed, which decides what some bounds may be.
    constructing: bool,
    /// The associated type whose bounds' proofs its demands are of.
    proving: Option<ProvedAssociated>,
    /// Whether it carries the proofs of its members and objects.
    expanding: bool,
    /// The item whose generics the proof's types are resolved in, and the one past whose
    /// parameters an associated type's own are read.
    resolving: (Option<DefId>, Option<DefId>),
}

impl<'tcx> ProofCx<'_, 'tcx> {
    pub(super) fn selected_proof(&self, selected: RustTraitRef<'tcx>, span: Span) -> Proof {
        let expanding = !self.inside.get();
        let key = ProvedKey {
            selected,
            span,
            members: self.members.get(),
            constructing: self.resolver.constructing.get(),
            proving: self.resolver.proved_associated(),
            expanding,
            resolving: (self.resolver.owner.get(), self.resolver.following.get()),
        };
        if let Some(proved) = self.proved.borrow().get(&key) {
            return proved.clone();
        }
        self.inside.set(true);
        let proof = self.made_proof(selected, span, expanding);
        self.inside.set(!expanding);
        self.proved.borrow_mut().insert(key, proof.clone());
        proof
    }

    /// The proof of `selected`, made as one asked for: carrying the proofs of its members and
    /// objects, where the proof being made asks for it as one of its members or supertraits.
    pub(super) fn asked_proof(&self, selected: RustTraitRef<'tcx>, span: Span) -> Proof {
        self.asking(|| self.selected_proof(selected, span))
    }

    /// What `making` makes, each proof in it made as one asked for: those of the methods of an
    /// object a proof carries, which a back end reads the members and objects of too.
    pub(super) fn asking<Made>(&self, making: impl FnOnce() -> Made) -> Made {
        let inside = self.inside.replace(false);
        let made = making();
        self.inside.set(inside);
        made
    }
}
