//! What the rest of the resolver asks of proofs: each made in the body's typing environment.

use super::super::BodyResolver;
use super::{ProofCx, copy_parts};
use crate::resolve::Resolver;
use crate::resolve::paths::std_path;
use crate::resolve::selection::{obligation_arguments, select_impl, std_trait_def};
use rustc_hir::def_id::DefId;
use rustc_middle::ty::{GenericArgs, GenericArgsRef, TraitRef as RustTraitRef, Ty, TypingEnv};
use rustc_span::Span;
use rydshift_ir::call::{
    EqCapability, Proof, ProofNode, ProofSource, Recurrence, TraitId, TrustedCapability,
};
use rydshift_ir::generics::TraitRef;
use rydshift_ir::std_item::StdTrait;

impl<'r, 'tcx> BodyResolver<'r, 'tcx> {
    pub(in crate::resolve) fn selected_proof(
        &self,
        selected: RustTraitRef<'tcx>,
        span: Span,
    ) -> Proof {
        ProofCx::of(self.resolver, self.typing_env, self.owner).selected_proof(selected, span)
    }

    /// The proof of `selected` an object is made of, which carries those of its supertraits.
    pub(in crate::resolve) fn object_proof(
        &self,
        selected: RustTraitRef<'tcx>,
        span: Span,
    ) -> Proof {
        ProofCx::of(self.resolver, self.typing_env, self.owner).object_proof(selected, span)
    }

    /// The proof of each bound with a runtime witness the associated type `associated` declares,
    /// at `arguments`.
    pub(in crate::resolve) fn associated_bound_proofs(
        &self,
        associated: DefId,
        arguments: GenericArgsRef<'tcx>,
        span: Span,
    ) -> Vec<Proof> {
        let proofs = ProofCx::of(self.resolver, self.typing_env, self.owner);
        proofs
            .associated_runtime_clauses(associated, arguments)
            .into_iter()
            .map(|(_, trait_ref, _)| proofs.selected_proof(trait_ref, span))
            .collect()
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
        ProofCx::of(self, typing_env, owner).declared_proofs(trait_refs, declared, span)
    }

    /// The proof of `trait_ref`, as `owner`, a body or an item, sees it.
    pub(in crate::resolve) fn proof_in(
        &self,
        owner: DefId,
        trait_ref: RustTraitRef<'tcx>,
        span: Span,
    ) -> Proof {
        let _declaration = self.declaring(owner);
        ProofCx::of(self, TypingEnv::post_analysis(self.tcx, owner), owner)
            .selected_proof(trait_ref, span)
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

impl<'tcx> ProofCx<'_, 'tcx> {
    pub(super) fn prove(
        &self,
        trait_id: StdTrait,
        self_ty: Ty<'tcx>,
        arguments: &[Ty<'tcx>],
        span: Span,
    ) -> Proof {
        let Some(def_id) = std_trait_def(self.resolver.tcx, trait_id) else {
            self.resolver
                .error(span, "rydshift: this standard trait has no definition");
            return Proof::new(ProofNode {
                trait_ref: TraitRef::of_types(
                    TraitId::Std(trait_id),
                    self.ty(self_ty, span),
                    arguments
                        .iter()
                        .copied()
                        .map(|argument| self.ty(argument, span))
                        .collect(),
                ),
                declared_trait_ref: None,
                source: ProofSource::Standard,
                type_arguments: Vec::new(),
                const_arguments: Vec::new(),
                nested: Box::new([]),
                supertraits: Vec::new(),
                members: Vec::new(),
                objects: Vec::new(),
                overflow: self
                    .owner
                    .as_local()
                    .map(|owner| self.resolver.decided_for(owner).overflow),
                layouts: None,
                eq: EqCapability::No,
                asserted: None,
                trusted: TrustedCapability::No,
                object_copy: None,
                recurrence: Recurrence::Own,
            });
        };
        self.selected_proof(
            RustTraitRef::new(
                self.resolver.tcx,
                def_id,
                obligation_arguments(self.resolver.tcx, def_id, self_ty, arguments),
            ),
            span,
        )
    }

    pub(super) fn try_prove(
        &self,
        trait_id: StdTrait,
        self_ty: Ty<'tcx>,
        arguments: &[Ty<'tcx>],
        span: Span,
    ) -> Option<Proof> {
        let def_id = std_trait_def(self.resolver.tcx, trait_id)?;
        let selected = RustTraitRef::new(
            self.resolver.tcx,
            def_id,
            obligation_arguments(self.resolver.tcx, def_id, self_ty, arguments),
        );
        select_impl(self.resolver.tcx, self.typing_env, selected)?;
        Some(self.selected_proof(selected, span))
    }

    /// The proof of each of `trait_refs`, each as `declared` declares it, that an item is handed
    /// a record or a marker for.
    pub(super) fn declared_proofs(
        &self,
        trait_refs: Vec<RustTraitRef<'tcx>>,
        declared: Declared<'tcx>,
        span: Span,
    ) -> Vec<Proof> {
        let resolver = self.resolver;
        let tcx = resolver.tcx;
        trait_refs
            .into_iter()
            .zip(declared.trait_refs)
            .filter(|(trait_ref, _)| {
                resolver.is_user(trait_ref.def_id)
                    || StdTrait::parse(&std_path(tcx, trait_ref.def_id)).is_some()
            })
            .filter(|(trait_ref, _)| {
                let Some(trait_ref) = resolver.resolve_trait_ref(*trait_ref, span) else {
                    return false;
                };
                !matches!(trait_ref.trait_id, TraitId::Std(trait_id) if trait_id.is_marker())
            })
            .map(|(trait_ref, declared_trait_ref)| {
                let mut proof = self.selected_proof(trait_ref, span);
                // The bound as the callee declares it names the callee's parameters.
                let _declaration = resolver.declaring(declared.by);
                proof.declared_trait_ref = resolver
                    .resolve_trait_ref(declared_trait_ref, span)
                    .map(Box::new);
                proof
            })
            .collect()
    }
}
