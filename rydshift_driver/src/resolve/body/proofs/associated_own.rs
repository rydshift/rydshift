//! The bounds an associated type generic over parameters of its own declares of them: what a
//! use of the type hands at the arguments it gives them, and where an impl's value of the type
//! meets the type's bounds, as rustc checks it.

use std::cell::Cell;

use rustc_hir::def_id::{DefId, LocalDefId};
use rustc_middle::ty::{
    Clause, EarlyBinder, GenericArgs, GenericArgsRef, ParamEnv, Ty, TypingEnv, TypingMode,
};
use rustc_span::Span;
use rustc_type_ir::elaborate::elaborate;
use rydshift_ir::call::{Proof, TraitId};

use super::ProofCx;
use crate::resolve::Resolver;
use crate::resolve::layouts::ProvedAssociated;

/// The trait clauses `associated`, an associated type, declares of its own parameters, with the
/// records they imply, at `args`: one for each of its declaration's `own_bounds`, in that order.
/// What they imply is decided on the declared clauses, as the declaration decides it
/// (`Resolver::generics`): at a use's concrete arguments a clause is proved where it is written,
/// and implies no record of its own there.
fn own_trait_clauses<'tcx>(
    resolver: &Resolver<'tcx>,
    associated: DefId,
    args: GenericArgsRef<'tcx>,
) -> Vec<Clause<'tcx>> {
    let tcx = resolver.tcx;
    let clauses = resolver
        .own_clauses(associated, GenericArgs::identity_for_item(tcx, associated))
        .into_iter()
        .filter(|(clause, _span)| clause.as_trait_clause().is_some())
        .collect();
    resolver
        .with_implied_records(clauses, true)
        .into_iter()
        .map(|(clause, _span)| {
            EarlyBinder::bind(tcx, clause)
                .instantiate(tcx, args)
                .skip_normalization()
        })
        .collect()
}

impl<'tcx> Resolver<'tcx> {
    /// Where the impl `impl_id` gives the associated type `associated_declaration` its value, at
    /// `args`, the impl's arguments of the trait and then the type's own: the impl's environment
    /// with what the type declares of its own parameters, their implicit `Sized` among it, which
    /// rustc proves of them where it projects the type through the impl.
    pub(in crate::resolve) fn associated_value_env(
        &self,
        impl_id: LocalDefId,
        associated_declaration: DefId,
        args: GenericArgsRef<'tcx>,
    ) -> TypingEnv<'tcx> {
        let tcx = self.tcx;
        let declared = self
            .own_clauses(associated_declaration, args)
            .into_iter()
            .map(|(clause, _span)| clause);
        let environment = ParamEnv::new(
            tcx,
            tcx.param_env_normalized_for_post_analysis(impl_id)
                .caller_bounds()
                .chain(elaborate(tcx, declared)),
        );
        TypingEnv::new(environment, TypingMode::PostAnalysis)
    }
}

impl<'r, 'tcx> ProofCx<'r, 'tcx> {
    /// Where the value of `associated_declaration`, an associated type of the trait the impl
    /// `impl_id` implements, at `args`, the impl's arguments of the trait and then the type's own,
    /// is proved to meet the type's bounds: in the impl's environment, with what the type declares
    /// of its own parameters, each handed after the impl's bounds.
    pub(super) fn associated_value(
        resolver: &'r Resolver<'tcx>,
        impl_id: LocalDefId,
        associated_declaration: DefId,
        args: GenericArgsRef<'tcx>,
    ) -> Self {
        let following = own_trait_clauses(resolver, associated_declaration, args);
        Self {
            resolver,
            typing_env: resolver.associated_value_env(impl_id, associated_declaration, args),
            owner: impl_id.to_def_id(),
            following,
            members: Cell::new(0),
            inside: Cell::new(false),
            asserting: Cell::new(false),
            making: std::cell::RefCell::default(),
            recurred: Cell::new(usize::MAX),
        }
    }

    /// The proof of each bound `associated` declares of its own parameters, at `args`, none for a
    /// marker: what a record's member of a bound of the type is handed.
    pub(super) fn associated_own_proofs(
        &self,
        associated: DefId,
        args: GenericArgsRef<'tcx>,
        span: Span,
    ) -> Vec<Option<Proof>> {
        let tcx = self.resolver.tcx;
        // One entry for each of the declaration's bounds, which the back ends read by place: a
        // bound whose trait does not resolve has been reported, and holds its place.
        own_trait_clauses(self.resolver, associated, args)
            .into_iter()
            .map(|clause| {
                let trait_ref = tcx
                    .instantiate_bound_regions_with_erased(clause.as_trait_clause()?)
                    .trait_ref;
                let resolved = self.resolver.resolve_trait_ref(trait_ref, span)?;
                (!matches!(resolved.trait_id, TraitId::Std(trait_id) if trait_id.is_marker()))
                    .then(|| self.selected_proof(trait_ref, span))
            })
            .collect()
    }
}

/// Proofs of the bounds on an associated type an impl gives its value.
pub(in crate::resolve) fn associated_value_proofs(
    resolver: &Resolver<'_>,
    impl_id: LocalDefId,
    associated_declaration: DefId,
    impl_associated: LocalDefId,
    span: Span,
) -> Vec<Proof> {
    let tcx = resolver.tcx;
    let Some(trait_ref) = tcx.impl_opt_trait_ref(impl_id) else {
        return Vec::new();
    };
    let trait_ref = trait_ref.instantiate_identity().skip_normalization();
    let concrete = tcx
        .type_of(impl_associated)
        .instantiate(tcx, GenericArgs::identity_for_item(tcx, impl_associated))
        .skip_normalization();
    // The declaration's bounds are of the trait's arguments and, where it is generic, its own:
    // the impl's item's own parameters, after the trait's.
    let args = GenericArgs::identity_for_item(tcx, impl_associated).rebase_onto(
        tcx,
        impl_id.to_def_id(),
        trait_ref.args,
    );
    associated_concrete_proofs(
        resolver,
        (impl_id, Some(impl_associated.to_def_id())),
        associated_declaration,
        args,
        concrete,
        span,
    )
}

/// Proofs of the bounds on an associated type an impl takes from its trait's default.
pub(in crate::resolve) fn associated_default_proofs<'tcx>(
    resolver: &Resolver<'tcx>,
    impl_id: LocalDefId,
    associated_declaration: DefId,
    args: GenericArgsRef<'tcx>,
    concrete: Ty<'tcx>,
    span: Span,
) -> Vec<Proof> {
    associated_concrete_proofs(
        resolver,
        (impl_id, None),
        associated_declaration,
        args,
        concrete,
        span,
    )
}

/// The proofs of the bounds of `associated_declaration` at `concrete`, in the impl `impl_id`,
/// whose item `value` gives the type its value, or none where the impl takes the default.
fn associated_concrete_proofs<'tcx>(
    resolver: &Resolver<'tcx>,
    (impl_id, value): (LocalDefId, Option<DefId>),
    associated_declaration: DefId,
    args: GenericArgsRef<'tcx>,
    concrete: Ty<'tcx>,
    span: Span,
) -> Vec<Proof> {
    let tcx = resolver.tcx;
    // What their sites demand of the type's own parameters each use of the bound hands.
    let _proving = resolver.proving(ProvedAssociated {
        declaration: associated_declaration,
        value,
    });
    let cx = ProofCx::associated_value(resolver, impl_id, associated_declaration, args);
    // The bounds are listed as the declaration lists them, at its own parameters, and proved at
    // the impl's: a concrete bound implies no records, and the back ends read them by place.
    let identity = GenericArgs::identity_for_item(tcx, associated_declaration);
    cx.associated_runtime_clauses(associated_declaration, identity)
        .into_iter()
        .map(|(_, bound, bound_span)| {
            let bound = EarlyBinder::bind(tcx, bound)
                .instantiate(tcx, args)
                .skip_normalization();
            let proof_span = if bound_span.is_dummy() {
                span
            } else {
                bound_span
            };
            cx.selected_proof(bound.with_replaced_self_ty(tcx, concrete), proof_span)
        })
        .collect()
}
