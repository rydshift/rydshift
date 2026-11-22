//! The proofs, at a proof's types, of the bounds its trait, one of the crate's, declares on its
//! type parameters and on its associated types: what a back end that holds one of those types
//! otherwise than the impl does writes the witness of such a bound at its own form from.

use rustc_hir::def::DefKind;
use rustc_middle::ty::{Clause, TraitRef as RustTraitRef, TyKind};
use rustc_span::Span;
use rydshift_ir::call::Proof;

use super::ProofCx;
use crate::resolve::selection::holds;

/// How deep the proofs of members' bounds nest at most: a member bound by a trait of the crate's
/// is proved with its own members' bounds, and an associated type may be its own trait's `Self`.
pub(super) const MEMBER_DEPTH: usize = 3;

impl<'tcx> ProofCx<'_, 'tcx> {
    /// The proof of each bound the trait of `selected`, where it is one of the crate's, declares
    /// on one of its type parameters or on one of its associated types without generics of its
    /// own, at `selected`'s types, in the order the trait declares them.
    pub(super) fn member_proofs(&self, selected: RustTraitRef<'tcx>, span: Span) -> Vec<Proof> {
        let tcx = self.resolver.tcx;
        let depth = self.members.get();
        if !self.resolver.is_user(selected.def_id) || depth >= MEMBER_DEPTH {
            return Vec::new();
        }
        let mut clauses: Vec<Clause<'tcx>> = self
            .resolver
            .with_implied_records(
                self.resolver.own_clauses(selected.def_id, selected.args),
                true,
            )
            .into_iter()
            .map(|(clause, _)| clause)
            .filter(|clause| {
                clause.as_trait_clause().is_some_and(|bound| {
                    matches!(bound.self_ty().skip_binder().kind(),
                        TyKind::Param(param) if param.index != 0)
                })
            })
            .collect();
        for associated in tcx.associated_items(selected.def_id).in_definition_order() {
            if !matches!(tcx.def_kind(associated.def_id), DefKind::AssocTy)
                || !tcx.generics_of(associated.def_id).own_params.is_empty()
            {
                continue;
            }
            clauses.extend(
                self.associated_runtime_clauses(associated.def_id, selected.args)
                    .into_iter()
                    .map(|(clause, _, _)| clause),
            );
        }
        self.members.set(depth.saturating_add(1));
        let proofs = clauses
            .into_iter()
            .filter_map(|clause| {
                let bound = tcx
                    .instantiate_bound_regions_with_erased(clause.as_trait_clause()?)
                    .trait_ref;
                // A bound the trait declares holds wherever the trait does; one rustc cannot
                // show here is left to the back end, which reports the bound it needs.
                ((self.resolver.is_user(bound.def_id) || self.runtime_trait(bound.def_id))
                    && holds(tcx, self.typing_env, clause))
                .then(|| self.selected_proof(bound, span))
            })
            .collect();
        self.members.set(depth);
        proofs
    }
}
