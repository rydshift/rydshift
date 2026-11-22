//! What a trait object's impl of its trait or a supertrait stands on beside its vtable: the impls
//! of the bounds its own trait declares on its associated types, at the types the object fixes
//! them to.

use rustc_hir::def::DefKind;
use rustc_middle::ty::{
    IsRigid, TraitRef as RustTraitRef, Ty, TyKind, TypeVisitableExt, Unnormalized,
};
use rustc_span::Span;
use rydshift_ir::call::{Proof, ProofSource, TypeIdentity};

use rydshift_ir::std_item::StdTrait;

use super::super::super::paths::std_path;
use super::ProofCx;

impl<'tcx> ProofCx<'_, 'tcx> {
    /// The proof of each bound of each associated type of the own trait of the trait object
    /// `selected` is of, in the order the trait declares them, at the type the object fixes the
    /// associated type to: generic code bound by the trait reaches them through the impl, as it
    /// does through an impl of the crate's, and the witness of a supertrait is generic at what
    /// the object's own is. A type set aside for `Self: Sized` is no type of the object's.
    pub(super) fn vtable_associated_proofs(
        &self,
        selected: RustTraitRef<'tcx>,
        span: Span,
    ) -> Vec<Proof> {
        let tcx = self.resolver.tcx;
        let TyKind::Dynamic(predicates, ..) = selected.self_ty().kind() else {
            return Vec::new();
        };
        let Some(principal) = predicates.principal() else {
            return Vec::new();
        };
        let own = tcx
            .instantiate_bound_regions_with_erased(principal)
            .with_self_ty(tcx, selected.self_ty());
        let mut proofs = Vec::new();
        for associated in tcx.associated_items(own.def_id).in_definition_order() {
            if associated.is_impl_trait_in_trait()
                || !matches!(tcx.def_kind(associated.def_id), DefKind::AssocTy)
                || tcx.generics_require_sized_self(associated.def_id)
            {
                continue;
            }
            let projection = Ty::new_projection(tcx, IsRigid::No, associated.def_id, own.args);
            let fixed = tcx
                .try_normalize_erasing_regions(self.typing_env, Unnormalized::new_wip(projection))
                .unwrap_or(projection);
            for (_, bound, _) in self.associated_runtime_clauses(associated.def_id, own.args) {
                proofs.push(self.selected_proof(bound.with_replaced_self_ty(tcx, fixed), span));
            }
        }
        proofs
    }

    /// Where `selected` is a trait object's `Any`, the identity of the object's type itself,
    /// which `TypeId::of` of it gives in generic code, apart from the identity of the value the
    /// object was made of, which its vtable gives.
    pub(super) fn vtable_identity(
        &self,
        selected: RustTraitRef<'tcx>,
        span: Span,
    ) -> Option<Proof> {
        let tcx = self.resolver.tcx;
        if StdTrait::parse(&std_path(tcx, selected.def_id)) != Some(StdTrait::Any) {
            return None;
        }
        let trait_ref = self.resolver.resolve_trait_ref(selected, span)?;
        let object = selected.self_ty();
        let mut proof = Proof::standard(trait_ref, Vec::new());
        proof.source = if object.has_param() {
            ProofSource::HandedTypeIdentity(self.resolver.identity_site(self.owner, span, object))
        } else {
            ProofSource::TypeIdentity(TypeIdentity(tcx.type_id_hash(object).as_u128()))
        };
        Some(proof)
    }
}
