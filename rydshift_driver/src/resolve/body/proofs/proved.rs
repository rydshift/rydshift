//! The proofs the crate has made, each by what it is made of, and which of them carry the proofs
//! of their members and objects. The proofs of a bound's members and objects prove bounds again a
//! level deeper, and each of those its own, so a bound met again is the proof already made, or the
//! levels multiply the work, and every place that proves it holds a proof of its own.

use rustc_hir::def_id::DefId;
use rustc_middle::ty::{Clause, TraitRef as RustTraitRef, TypeVisitableExt, TypingEnv, TypingMode};
use rustc_span::Span;
use rydshift_ir::call::{Proof, Recurrence};
use rydshift_ir::operator::Overflow;

use super::ProofCx;
use crate::resolve::layouts::ProvedAssociated;

/// What a proof is made of. Where it is asked for is not: that names only where a failure to make
/// it is reported, and a proof that failed is not kept.
#[derive(Clone, PartialEq, Eq, Hash)]
pub(in crate::resolve) struct ProvedKey<'tcx> {
    selected: RustTraitRef<'tcx>,
    context: ProvedContext<'tcx>,
    /// How deep the proofs of members' bounds nest where it is made.
    members: usize,
    /// Whether a value is being constructed, which decides what some bounds may be.
    constructing: bool,
    /// Whether a projection of a known type is kept as written.
    pinning: bool,
    /// The associated type whose bounds' proofs its demands are of.
    proving: Option<ProvedAssociated>,
    /// Whether it carries the proofs of its members and objects.
    expanding: bool,
    /// Whether it is made inside the proof of a program's `Eq` that writes its own
    /// `assert_receiver_is_total_eq`, where a proof of `PartialEq` does not carry that again.
    asserting: bool,
}

/// Whose a proof is.
#[derive(Clone, PartialEq, Eq, Hash)]
enum ProvedContext<'tcx> {
    /// The item's own: proved in its environment, with the bounds of an associated type's own
    /// parameters that hold past its, and resolved in the generics of the item `resolving` names
    /// and of the one past whose parameters an associated type's own are read.
    Item {
        typing_env: TypingEnv<'tcx>,
        owner: DefId,
        following: Vec<Clause<'tcx>>,
        resolving: (Option<DefId>, Option<DefId>),
    },
    /// Every item's that proves it: a bound of concrete types, which no item's own bounds prove,
    /// is the same proof wherever it is proved, but for what its arithmetic does on overflow.
    Concrete { overflow: Option<Overflow> },
}

impl<'tcx> ProofCx<'_, 'tcx> {
    /// What the proof of `selected` made here is made of.
    fn proved_key(&self, selected: RustTraitRef<'tcx>, expanding: bool) -> ProvedKey<'tcx> {
        let concrete = !selected.has_non_region_param()
            && !selected.has_opaque_types()
            && !selected.has_infer()
            && !selected.has_placeholders()
            && !selected.has_escaping_bound_vars()
            && matches!(self.typing_env.typing_mode(), TypingMode::PostAnalysis)
            && self
                .typing_env
                .param_env
                .caller_bounds()
                .chain(self.following.iter().copied())
                .all(|clause| clause.has_non_region_param());
        let (selected, context) = if concrete {
            (
                self.resolver.tcx.erase_and_anonymize_regions(selected),
                ProvedContext::Concrete {
                    overflow: self.overflow(),
                },
            )
        } else {
            (
                selected,
                ProvedContext::Item {
                    typing_env: self.typing_env,
                    owner: self.owner,
                    following: self.following.clone(),
                    resolving: (self.resolver.owner.get(), self.resolver.following.get()),
                },
            )
        };
        ProvedKey {
            selected,
            members: self.members.get(),
            constructing: self.resolver.constructing.get(),
            pinning: self.resolver.pinning.get(),
            // An associated type's bound decides only what a site demands of the type's own
            // parameters, which a proof of concrete types names none of.
            proving: match context {
                ProvedContext::Concrete { .. } => None,
                ProvedContext::Item { .. } => self.resolver.proved_associated(),
            },
            context,
            expanding,
            asserting: self.asserting.get(),
        }
    }

    pub(super) fn selected_proof(&self, selected: RustTraitRef<'tcx>, span: Span) -> Proof {
        let expanding = !self.inside.get();
        let key = self.proved_key(selected, expanding);
        // While a type's fields are searched, what goes unreported and what is recorded of the
        // search is not what a proof made elsewhere did.
        let kept = !self.resolver.quiet.get();
        if kept && let Some(proved) = self.resolver.kept_proof(&key, self.owner) {
            return proved;
        }
        let reported = self.resolver.reported.get();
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
        let made = self.resolver.begin_proof(self.owner);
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
        let keep = !past && kept && self.resolver.reported.get() == reported;
        self.resolver
            .end_proof(made, keep.then(|| (key, proof.clone())));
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
