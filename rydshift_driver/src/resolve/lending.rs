//! Which `&mut` parameters a function only passes: their borrow ends with the call, so nothing it
//! gives back or keeps can hold it.

use rustc_hir::def_id::DefId;
use rustc_middle::ty::{Mutability, Region, RegionKind, TyKind};
use rydshift_ir::item::Lending;

use super::Resolver;

impl<'tcx> Resolver<'tcx> {
    /// What each parameter of the function `def_id` lends, in order. A `&'r mut T` is passed
    /// where `'r` is the function's own, late-bound, so no where clause names it, and nothing
    /// else in the signature does. An impl's method lends what its trait's requirement lends.
    pub(in crate::resolve) fn lending(&self, def_id: DefId) -> Vec<Lending> {
        let tcx = self.tcx;
        if tcx.impl_of_assoc(def_id).is_some()
            && let Some(declared) = tcx.associated_item(def_id).trait_item_def_id()
        {
            return self.lending(declared);
        }
        let signature = tcx
            .fn_sig(def_id)
            .instantiate_identity()
            .skip_normalization()
            .skip_binder();
        // An async body holds what it is handed across its suspensions, and an `impl Trait` it
        // gives captures every borrow in scope.
        let keeps_every_borrow = tcx.asyncness(def_id).is_async()
            || signature.output().walk().any(|part| {
                part.as_type().is_some_and(|ty| {
                    matches!(ty.kind(), TyKind::Alias(_, alias) if alias.kind.try_to_opaque().is_some())
                })
            });
        let occurrences = |region: Region<'tcx>| {
            signature
                .inputs_and_output
                .iter()
                .flat_map(|ty| ty.walk())
                .filter(|part| part.as_region() == Some(region))
                .count()
        };
        signature
            .inputs()
            .iter()
            .map(|input| match input.kind() {
                TyKind::Ref(region, _, Mutability::Mut)
                    if !keeps_every_borrow
                        && matches!(region.kind(), RegionKind::ReBound(..))
                        && occurrences(*region) == 1 =>
                {
                    Lending::Passed
                }
                _ => Lending::Kept,
            })
            .collect()
    }
}
