//! The proofs a context has made, each by what it is made of, and which of them carry the proofs
//! of their members and objects.

use rustc_hir::def_id::DefId;
use rustc_middle::ty::TraitRef as RustTraitRef;
use rustc_span::Span;
use rydshift_ir::call::{Proof, Recurrence};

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
    /// Whether it is made inside the proof of a program's `Eq` that writes its own
    /// `assert_receiver_is_total_eq`, where a proof of `PartialEq` does not carry that again.
    asserting: bool,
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
            asserting: self.asserting.get(),
        };
        if let Some(proved) = self.proved.borrow().get(&key) {
            return proved.clone();
        }
        let tcx = self.resolver.tcx;
        let erased = tcx.erase_and_anonymize_regions(selected);
        let depth = self.making.borrow().len();
        let open = self.making.borrow().iter().position(|made| *made == erased);
        // Made again inside itself, the proof is that one's record, and is not made past what
        // chooses its impl: what it stands on is finite, as rustc refuses an impl bounded by itself.
        if let Some(open) = open {
            self.recurred.set(self.recurred.get().min(open));
            return self.made_proof(selected, span, false, Recurrence::Enclosing);
        }
        self.making.borrow_mut().push(erased);
        let outer = self.recurred.replace(usize::MAX);
        self.inside.set(true);
        let proof = self.made_proof(selected, span, expanding, Recurrence::Own);
        self.inside.set(!expanding);
        self.making.borrow_mut().pop();
        // A proof that refers back past itself is of this place alone, and so is what holds it.
        let recurred = self.recurred.get();
        let past = recurred < depth;
        self.recurred
            .set(outer.min(if past { recurred } else { usize::MAX }));
        if !past {
            self.proved.borrow_mut().insert(key, proof.clone());
        }
        proof
    }

    /// The proof of `selected` an object is made of: with the proof of each supertrait its
    /// vtable holds the record of, which the proof of a bound of generic code does not carry.
    pub(super) fn object_proof(&self, selected: RustTraitRef<'tcx>, span: Span) -> Proof {
        let mut proof = self.selected_proof(selected, span);
        if proof.supertraits.is_empty() {
            proof.supertraits = self.asking(|| {
                self.record_supertraits(selected)
                    .into_iter()
                    .map(|supertrait| self.selected_proof(supertrait, span))
                    .collect()
            });
        }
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
