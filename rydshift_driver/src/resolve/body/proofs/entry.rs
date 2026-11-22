//! What the rest of the resolver asks of proofs: each made in the body's typing environment.

use super::super::BodyResolver;
use super::{ProofCx, copy_parts};
use crate::resolve::Resolver;
use crate::resolve::paths::std_path;
use rustc_hir::def_id::DefId;
use rustc_middle::ty::{GenericArgs, GenericArgsRef, TraitRef as RustTraitRef, Ty, TypingEnv};
use rustc_span::Span;
use rydshift_ir::call::{Proof, TraitId};
use rydshift_ir::host::swift::conformance::ConformanceKind;
use rydshift_ir::std_item::StdTrait;

impl<'r, 'tcx> BodyResolver<'r, 'tcx> {
    pub(in crate::resolve) fn selected_proof(
        &self,
        selected: RustTraitRef<'tcx>,
        span: Span,
    ) -> Proof {
        ProofCx::of(self.resolver, self.typing_env, self.owner).selected_proof(selected, span)
    }

    pub(in crate::resolve) fn prove(
        &self,
        trait_id: StdTrait,
        self_ty: Ty<'tcx>,
        arguments: &[Ty<'tcx>],
        span: Span,
    ) -> Proof {
        ProofCx::of(self.resolver, self.typing_env, self.owner)
            .prove(trait_id, self_ty, arguments, span)
    }

    pub(in crate::resolve) fn try_prove(
        &self,
        trait_id: StdTrait,
        self_ty: Ty<'tcx>,
        arguments: &[Ty<'tcx>],
        span: Span,
    ) -> Option<Proof> {
        ProofCx::of(self.resolver, self.typing_env, self.owner)
            .try_prove(trait_id, self_ty, arguments, span)
    }

    pub(in crate::resolve) fn copy_bound_parts(&self, ty: Ty<'tcx>, span: Span) -> Vec<Proof> {
        ProofCx::of(self.resolver, self.typing_env, self.owner).copy_bound_parts(ty, span)
    }

    pub(in crate::resolve) fn extend_copy_bound_parts(
        &self,
        ty: Ty<'tcx>,
        span: Span,
        parts: &mut Vec<Proof>,
    ) {
        for proof in self.copy_bound_parts(ty, span) {
            copy_parts::insert_bound_part(parts, proof);
        }
    }

    pub(in crate::resolve) fn type_is_copy(&self, ty: Ty<'tcx>) -> bool {
        self.resolver
            .tcx
            .type_is_copy_modulo_regions(self.typing_env, ty)
    }
}

/// The bounds an item declares, at its own parameters, as its callers' proofs keep them.
pub(in crate::resolve) struct Declared<'tcx> {
    pub(in crate::resolve) trait_refs: Vec<RustTraitRef<'tcx>>,
    /// The item that declares them, whose parameters they name.
    pub(in crate::resolve) by: DefId,
}

impl<'tcx> Resolver<'tcx> {
    /// The proof of each bound `def_id` declares, at `arguments`, that an item is handed a record
    /// or a marker for, where `owner`, a body or an item, sees it in `typing_env`.
    pub(in crate::resolve) fn bound_proofs_in(
        &self,
        typing_env: TypingEnv<'tcx>,
        owner: DefId,
        def_id: DefId,
        arguments: GenericArgsRef<'tcx>,
        span: Span,
    ) -> Vec<Proof> {
        let identity = GenericArgs::identity_for_item(self.tcx, def_id);
        self.proofs_in(
            typing_env,
            owner,
            self.elaborated_trait_refs(def_id, arguments, span),
            Declared {
                trait_refs: self.elaborated_trait_refs(def_id, identity, span),
                by: def_id,
            },
            span,
        )
    }

    /// The proof of each of `trait_refs`, each as `declared` declares it, that an item is handed
    /// a record or a marker for, where `owner` sees it in `typing_env`.
    pub(in crate::resolve) fn proofs_in(
        &self,
        typing_env: TypingEnv<'tcx>,
        owner: DefId,
        trait_refs: Vec<RustTraitRef<'tcx>>,
        declared: Declared<'tcx>,
        span: Span,
    ) -> Vec<Proof> {
        let tcx = self.tcx;
        let proving = ProofCx::of(self, typing_env, owner);
        trait_refs
            .into_iter()
            .zip(declared.trait_refs)
            .filter(|(trait_ref, _)| {
                self.is_user(trait_ref.def_id)
                    || StdTrait::parse(&std_path(tcx, trait_ref.def_id)).is_some()
            })
            // A bound by a protocol Swift's own types conform to bounds Swift's generic code as
            // itself, and nothing is handed for it.
            .filter(|(trait_ref, _)| {
                !matches!(
                    self.conformance_of(trait_ref.def_id),
                    Some((_, ConformanceKind::Direct))
                )
            })
            .filter(|(trait_ref, _)| {
                let Some(trait_ref) = self.resolve_trait_ref(*trait_ref, span) else {
                    return false;
                };
                !matches!(trait_ref.trait_id, TraitId::Std(trait_id) if trait_id.is_marker())
            })
            .map(|(trait_ref, declared_trait_ref)| {
                let mut proof = proving.selected_proof(trait_ref, span);
                // The bound as the callee declares it names the callee's parameters.
                let _declaration = self.declaring(declared.by);
                proof.declared_trait_ref = self
                    .resolve_trait_ref(declared_trait_ref, span)
                    .map(Box::new);
                proof
            })
            .collect()
    }

    /// The proof that `self_ty` implements `trait_id`, where `owner`, a body or an item, sees it,
    /// if it does.
    pub(in crate::resolve) fn try_prove_in(
        &self,
        owner: DefId,
        trait_id: StdTrait,
        self_ty: Ty<'tcx>,
        span: Span,
    ) -> Option<Proof> {
        let _declaration = self.declaring(owner);
        ProofCx::of(self, TypingEnv::post_analysis(self.tcx, owner), owner).try_prove(
            trait_id,
            self_ty,
            &[],
            span,
        )
    }
}
