//! The proofs an impl's record is made with: one of each bound it declares that has a record.

use rustc_hir::def_id::DefId;
use rustc_middle::ty::GenericArgsRef;
use rustc_span::Span;
use rydshift_ir::call::Proof;
use rydshift_ir::generics::TraitRef;
use rydshift_ir::std_item::StdTrait;

use super::super::super::paths::{is_erased_runtime_type, std_path};
use super::ProofCx;

impl<'tcx> ProofCx<'_, 'tcx> {
    /// The proofs of the bounds of `impl_id`, instantiated at `arguments`, that its record is
    /// handed.
    pub(super) fn impl_bound_proofs(
        &self,
        impl_id: DefId,
        arguments: GenericArgsRef<'tcx>,
        span: Span,
    ) -> Vec<Proof> {
        let tcx = self.resolver.tcx;
        let proofs = self
            .resolver
            .elaborated_trait_refs(impl_id, arguments, span)
            .into_iter()
            .filter(|trait_ref| !is_erased_runtime_type(tcx, self.normalize(trait_ref.self_ty())))
            .filter(|trait_ref| {
                self.resolver.is_user(trait_ref.def_id)
                    || self.runtime_trait(trait_ref.def_id)
                    || StdTrait::parse(&std_path(tcx, trait_ref.def_id)) == Some(StdTrait::Eq)
            })
            .map(|trait_ref| self.selected_proof(trait_ref, span))
            .collect::<Vec<_>>();
        // A marker bound is handed as the records of its supertraits, but for one the impl
        // declares itself, as it declares the records a standard bound implies.
        let declared: Vec<TraitRef> = proofs
            .iter()
            .filter(|proof| self.runtime_trait_id(proof.trait_ref.trait_id))
            .map(|proof| proof.trait_ref.clone())
            .collect();
        proofs
            .into_iter()
            .flat_map(|proof| {
                if self.runtime_trait_id(proof.trait_ref.trait_id) {
                    vec![proof]
                } else {
                    proof
                        .supertraits
                        .iter()
                        .filter(|supertrait| !declared.contains(&supertrait.trait_ref))
                        .cloned()
                        .collect()
                }
            })
            .collect()
    }
}
