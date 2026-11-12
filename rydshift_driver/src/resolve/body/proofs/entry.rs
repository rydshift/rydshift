//! What the rest of the resolver asks of proofs: each made in the body's typing environment.

use super::super::BodyResolver;
use super::{ProofCx, copy_parts};
use crate::resolve::Resolver;
use rustc_hir::def_id::DefId;
use rustc_middle::ty::{TraitRef as RustTraitRef, Ty, TypingEnv};
use rustc_span::Span;
use rydshift_ir::call::Proof;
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

impl<'tcx> Resolver<'tcx> {
    /// The proof that `self_ty` implements `trait_id`, where `owner`, a body or an item, sees it,
    /// if it does.
    pub(in crate::resolve) fn try_prove_in(
        &self,
        owner: DefId,
        trait_id: StdTrait,
        self_ty: Ty<'tcx>,
        span: Span,
    ) -> Option<Proof> {
        ProofCx::of(self, TypingEnv::post_analysis(self.tcx, owner), owner).try_prove(
            trait_id,
            self_ty,
            &[],
            span,
        )
    }
}
