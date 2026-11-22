//! What the standard library's `Default` of an iterator adapter makes it of beyond what its impl
//! asks: whether the iterator a fuse holds is a `FusedIterator`, which it keeps once it ends, and
//! the `Clone` of what `Cloned` clones.

use rustc_middle::ty::{IsRigid, TraitRef as RustTraitRef, Ty, TyKind};
use rustc_span::{Span, sym};
use rydshift_ir::call::Proof;
use rydshift_ir::std_item::StdTrait;
use rydshift_ir::std_item::iterator_type::StdIterator;
use rydshift_ir::types::StdAssociatedType;

use super::super::super::paths::std_path;
use super::super::super::selection::select_impl;
use super::ProofCx;

impl<'tcx> ProofCx<'_, 'tcx> {
    /// The proofs `Default` of `Fuse` or `Flatten` is made with, of `FusedIterator` of what it
    /// fuses where it is one, and `Default` of `Cloned`, of `Clone` of what it clones.
    pub(super) fn default_adapter_proofs(
        &self,
        selected: RustTraitRef<'tcx>,
        span: Span,
    ) -> Vec<Proof> {
        let tcx = self.resolver.tcx;
        if tcx.get_diagnostic_item(sym::Default) != Some(selected.def_id) {
            return Vec::new();
        }
        let TyKind::Adt(adt, arguments) = selected.self_ty().kind() else {
            return Vec::new();
        };
        let Some(adapted) = arguments.types().next() else {
            return Vec::new();
        };
        match StdIterator::parse(&std_path(tcx, adt.did())) {
            Some(StdIterator::Fuse | StdIterator::Flatten) => {
                let Some(fused) = tcx.lang_items().fused_iterator_trait() else {
                    return Vec::new();
                };
                let trait_ref = RustTraitRef::new(tcx, fused, [adapted]);
                if select_impl(tcx, self.typing_env, trait_ref).is_none() {
                    return Vec::new();
                }
                vec![self.selected_proof(trait_ref, span)]
            }
            Some(StdIterator::Cloned) => self
                .cloned_item(adapted)
                .map(|item| self.prove(StdTrait::Clone, item, &[], span))
                .into_iter()
                .collect(),
            Some(_) | None => Vec::new(),
        }
    }

    /// What `Cloned` of `adapted` clones: what the borrows it gives refer to.
    fn cloned_item(&self, adapted: Ty<'tcx>) -> Option<Ty<'tcx>> {
        let tcx = self.resolver.tcx;
        let iterator = tcx.get_diagnostic_item(sym::Iterator)?;
        let item = tcx
            .associated_item_def_ids(iterator)
            .iter()
            .copied()
            .find(|associated| {
                StdAssociatedType::parse(tcx.item_name(*associated).as_str())
                    == Some(StdAssociatedType::Item)
            })?;
        let given = self.normalize(Ty::new_projection(tcx, IsRigid::No, item, [adapted]));
        match given.kind() {
            TyKind::Ref(_, referred, _) => Some(*referred),
            _ => None,
        }
    }
}
