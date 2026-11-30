//! The proofs of what a binding is handed that conforms to a protocol of Swift's, and of what a
//! requirement gives.

use rustc_hir::def_id::{DefId, LocalDefId};
use rustc_middle::ty::{GenericArgsRef, TraitRef, TyKind};
use rustc_span::Span;
use rydshift_ir::call::Proof;
use rydshift_ir::host::swift::conformance::ConformanceKind;

use crate::resolve::Resolver;
use crate::resolve::body::BodyResolver;

impl<'tcx> BodyResolver<'_, 'tcx> {
    /// The proof of each bound of the binding `def_id`, at `generic_args`, by a protocol a type
    /// conforms to itself: how what it is handed conforms.
    pub(super) fn conformer_proofs(
        &self,
        def_id: DefId,
        generic_args: GenericArgsRef<'tcx>,
        span: Span,
    ) -> Vec<Proof> {
        self.resolver
            .elaborated_trait_refs(def_id, generic_args, span)
            .into_iter()
            .filter(|trait_ref| self.resolver.conforms_itself(trait_ref.def_id))
            .map(|trait_ref| self.selected_proof(trait_ref, span))
            .collect()
    }
}

impl<'tcx> Resolver<'tcx> {
    /// Whether the trait `def_id` stands for a protocol a type conforms to itself.
    pub(in crate::resolve) fn conforms_itself(&self, def_id: DefId) -> bool {
        matches!(
            self.conformance_of(def_id),
            Some((_, ConformanceKind::Direct))
        )
    }

    /// The proof that what each function of `impl_id`, an impl of a trait that stands for such a
    /// protocol, gives conforms as its requirement says: none of any other impl's.
    pub(in crate::resolve) fn given_proofs(&self, impl_id: LocalDefId) -> Vec<Proof> {
        let tcx = self.tcx;
        let direct = tcx
            .impl_opt_trait_ref(impl_id)
            .is_some_and(|trait_ref| self.conforms_itself(trait_ref.skip_binder().def_id));
        if !direct {
            return Vec::new();
        }
        let mut proofs = Vec::new();
        for item in tcx.associated_items(impl_id).in_definition_order() {
            if !item.is_fn() {
                continue;
            }
            let output = tcx
                .instantiate_bound_regions_with_erased(
                    tcx.fn_sig(item.def_id)
                        .instantiate_identity()
                        .skip_normalization(),
                )
                .output();
            let given = self.normalized(output);
            let TyKind::Alias(_, alias) = given.kind() else {
                continue;
            };
            let Some(opaque) = alias.kind.try_to_opaque() else {
                continue;
            };
            for (clause, _) in tcx.explicit_item_bounds(opaque).skip_binder() {
                let Some(bound) = clause.as_trait_clause() else {
                    continue;
                };
                let trait_def = bound.skip_binder().def_id();
                if self.conforms_itself(trait_def) {
                    proofs.push(self.proof_in(
                        item.def_id,
                        TraitRef::new(tcx, trait_def, [given]),
                        tcx.def_span(item.def_id),
                    ));
                }
            }
        }
        proofs
    }
}
