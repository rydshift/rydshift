//! What a trait object's impl of its trait or a supertrait stands on beside its vtable: the impls
//! of the bounds its own trait declares on its associated types, at the types the object fixes
//! them to.

use rustc_hir::def::DefKind;
use rustc_middle::ty::{
    EarlyBinder, GenericArgs, IsRigid, TraitRef as RustTraitRef, Ty, TyKind, TypeVisitableExt,
    Unnormalized,
};
use rustc_span::Span;
use rydshift_ir::call::supertraits::SupertraitStep;
use rydshift_ir::call::{Proof, ProofSource, TypeIdentity};

use rydshift_ir::std_item::StdTrait;

use super::super::super::paths::std_path;
use super::ProofCx;

impl<'tcx> ProofCx<'_, 'tcx> {
    /// The proof of each bound of each associated type of the own trait of the trait object
    /// `selected` is of, in the order the trait declares them, at the type the object fixes the
    /// associated type to: generic code bound by the trait reaches them through the impl, as it
    /// does through an impl of the crate's, and the witness of a supertrait is generic at what
    /// the object's own is. A type set aside for `Self: Sized` is no type of the object's. After
    /// them, those of each supertrait of the standard library's that binds one itself: the
    /// iterator of an `IntoIterator` and the hasher of a `BuildHasher`, whose impl generic code
    /// bound by the supertrait steps what it makes by.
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
        self.associated_bound_proofs(own, span, &mut proofs);
        // Through each supertrait of the crate's, once each.
        let mut pending = vec![own];
        let mut seen = vec![own.def_id];
        while let Some(current) = pending.pop() {
            if !self.resolver.is_user(current.def_id) {
                continue;
            }
            for supertrait in self.record_supertraits(current) {
                if seen.contains(&supertrait.def_id) {
                    continue;
                }
                seen.push(supertrait.def_id);
                let binds =
                    StdTrait::parse(&std_path(tcx, supertrait.def_id)).is_some_and(|held| {
                        held == StdTrait::BuildHasher
                            || (held.object_only_holds() && !held.is_marker())
                    });
                if binds {
                    self.associated_bound_proofs(supertrait, span, &mut proofs);
                } else {
                    pending.push(supertrait);
                }
            }
        }
        proofs
    }

    /// The proof of each bound the object's own trait, and each supertrait of the crate's it
    /// reaches at each of the arguments it reaches it at, declares of other than `Self`, at the
    /// types the object gives that trait: what the object's witness of each trait is handed for
    /// the trait's own.
    pub(super) fn vtable_reached_proofs(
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
        let mut pending = vec![own];
        let mut seen = vec![own];
        while let Some(current) = pending.pop() {
            if !self.resolver.is_user(current.def_id) {
                continue;
            }
            let identity = GenericArgs::identity_for_item(tcx, current.def_id);
            let declared = self
                .resolver
                .with_implied_records(self.resolver.own_clauses(current.def_id, identity), true);
            for (clause, _) in declared {
                let Some(bound) = clause.as_trait_clause() else {
                    continue;
                };
                let bound = tcx.instantiate_bound_regions_with_erased(bound).trait_ref;
                if matches!(bound.self_ty().kind(), TyKind::Param(param) if param.index == 0)
                    || !(self.resolver.is_user(bound.def_id) || self.runtime_trait(bound.def_id))
                {
                    continue;
                }
                let at_object = EarlyBinder::bind(tcx, bound)
                    .instantiate(tcx, current.args)
                    .skip_normalization();
                let at_object = tcx
                    .try_normalize_erasing_regions(
                        self.typing_env,
                        Unnormalized::new_wip(at_object),
                    )
                    .unwrap_or(at_object);
                proofs.push(self.selected_proof(at_object, span));
            }
            for supertrait in self.record_supertraits(current) {
                if !seen.contains(&supertrait) {
                    seen.push(supertrait);
                    pending.push(supertrait);
                }
            }
        }
        proofs
    }

    /// The supertraits an object's own trait reaches the trait of `selected`, an impl its vtable
    /// is of, through.
    pub(super) fn vtable_supertrait_steps(
        &self,
        selected: RustTraitRef<'tcx>,
        span: Span,
    ) -> Vec<SupertraitStep> {
        let TyKind::Dynamic(predicates, ..) = selected.self_ty().kind() else {
            self.resolver
                .error(span, "rydshift: vtable proof is not for a trait object");
            return Vec::new();
        };
        let Some(principal) = predicates.principal() else {
            self.resolver
                .error(span, "rydshift: trait object has no principal trait");
            return Vec::new();
        };
        let root = self
            .resolver
            .tcx
            .instantiate_bound_regions_with_erased(principal)
            .with_self_ty(self.resolver.tcx, selected.self_ty());
        self.supertrait_path(root, selected)
            .and_then(|path| self.steps(path, span))
            .unwrap_or_default()
    }

    /// The proof of each bound of each associated type of `trait_ref`'s trait, at the type
    /// `trait_ref` fixes it to, in the order the trait declares them.
    fn associated_bound_proofs(
        &self,
        trait_ref: RustTraitRef<'tcx>,
        span: Span,
        proofs: &mut Vec<Proof>,
    ) {
        let tcx = self.resolver.tcx;
        for associated in tcx.associated_items(trait_ref.def_id).in_definition_order() {
            if associated.is_impl_trait_in_trait()
                || !matches!(tcx.def_kind(associated.def_id), DefKind::AssocTy)
                || tcx.generics_require_sized_self(associated.def_id)
            {
                continue;
            }
            let projection =
                Ty::new_projection(tcx, IsRigid::No, associated.def_id, trait_ref.args);
            let fixed = tcx
                .try_normalize_erasing_regions(self.typing_env, Unnormalized::new_wip(projection))
                .unwrap_or(projection);
            for (_, bound, _) in self.associated_runtime_clauses(associated.def_id, trait_ref.args)
            {
                proofs.push(self.selected_proof(bound.with_replaced_self_ty(tcx, fixed), span));
            }
        }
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
