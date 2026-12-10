//! The proofs of the bounds of associated types generic over parameters of their own whose
//! associated types a body's values are of, as `<C::Span<V> as Described>::Part`: a back end
//! that holds a value of one as its witness gives it needs the witness of the bound, which no call
//! at the site of the value hands where it is dropped or given its type.

use rustc_data_structures::fx::FxHashSet;
use rustc_hir::def_id::DefId;
use rustc_middle::ty::{
    GenericArgsRef, GenericParamDefKind, TraitRef as RustTraitRef, Ty, TyKind, TypeVisitableExt,
    Unnormalized,
};
use rydshift_ir::call::Proof;

use super::BodyResolver;

impl<'tcx> BodyResolver<'_, 'tcx> {
    /// The proof of each bound of an associated type generic over parameters of its own whose
    /// own associated type this body's values or its closures' are of, each once.
    pub(in crate::resolve) fn erased_proofs(&self) -> Vec<Proof> {
        let tcx = self.resolver.tcx;
        let mut proofs = self.erased.clone();
        let mut raw_seen: FxHashSet<Ty<'tcx>> = FxHashSet::default();
        let mut seen_assoc: FxHashSet<(DefId, GenericArgsRef<'tcx>)> = FxHashSet::default();
        let mut seen: FxHashSet<RustTraitRef<'tcx>> = FxHashSet::default();
        for expr in &self.thir.exprs {
            if !expr.ty.has_aliases() || !raw_seen.insert(expr.ty) {
                continue;
            }
            let ty = tcx.erase_and_anonymize_regions(
                tcx.try_normalize_erasing_regions(self.typing_env, Unnormalized::new_wip(expr.ty))
                    .unwrap_or(expr.ty),
            );
            for part in ty.walk() {
                let Some(part) = part.as_type() else {
                    continue;
                };
                let TyKind::Alias(_, alias) = part.kind() else {
                    continue;
                };
                // A value of such a type is dropped, and so is what it gives, through the
                // witnesses of its bounds, which no expression need name.
                if let Some(generic) = alias.kind.try_to_projection()
                    && tcx
                        .generics_of(generic)
                        .own_params
                        .iter()
                        .any(|param| !matches!(param.kind, GenericParamDefKind::Lifetime))
                    && seen_assoc.insert((generic, alias.args))
                {
                    for proof in self.associated_bound_proofs(generic, alias.args, expr.span) {
                        if !proofs
                            .iter()
                            .any(|known| known.trait_ref == proof.trait_ref)
                        {
                            proofs.push(proof);
                        }
                    }
                }
                if alias.kind.try_to_projection().is_none() {
                    continue;
                }
                let TyKind::Alias(_, held) = alias.self_ty().kind() else {
                    continue;
                };
                let Some(generic) = held.kind.try_to_projection() else {
                    continue;
                };
                let own_types = tcx
                    .generics_of(generic)
                    .own_params
                    .iter()
                    .any(|param| !matches!(param.kind, GenericParamDefKind::Lifetime));
                let trait_ref = alias.trait_ref(tcx);
                if !own_types || !seen.insert(trait_ref) {
                    continue;
                }
                let proof = self.selected_proof(trait_ref, expr.span);
                if !proofs
                    .iter()
                    .any(|known| known.trait_ref == proof.trait_ref)
                {
                    proofs.push(proof);
                }
            }
        }
        proofs
    }
}
