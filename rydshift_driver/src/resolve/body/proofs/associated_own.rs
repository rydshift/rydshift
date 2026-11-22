//! The bounds an associated type generic over parameters of its own declares of them: what a
//! use of the type hands at the arguments it gives them, and where an impl's value of the type
//! meets the type's bounds, as rustc checks it.

use std::cell::Cell;

use rustc_hir::def_id::{DefId, LocalDefId};
use rustc_middle::ty::{Clause, GenericArgsRef, ParamEnv, TypingEnv, TypingMode};
use rustc_span::Span;
use rustc_type_ir::elaborate::elaborate;
use rydshift_ir::call::{Proof, TraitId};

use super::ProofCx;
use crate::resolve::Resolver;

/// The trait clauses `associated`, an associated type, declares of its own parameters, at `args`,
/// with the records they imply: those its declaration's `own_bounds` resolves, in that order.
fn own_trait_clauses<'tcx>(
    resolver: &Resolver<'tcx>,
    associated: DefId,
    args: GenericArgsRef<'tcx>,
) -> Vec<Clause<'tcx>> {
    let clauses = resolver
        .own_clauses(associated, args)
        .into_iter()
        .filter(|(clause, _span)| clause.as_trait_clause().is_some())
        .collect();
    resolver
        .with_implied_records(clauses, true)
        .into_iter()
        .map(|(clause, _span)| clause)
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
        own_trait_clauses(self.resolver, associated, args)
            .into_iter()
            .filter_map(|clause| {
                let trait_ref = tcx
                    .instantiate_bound_regions_with_erased(clause.as_trait_clause()?)
                    .trait_ref;
                let resolved = self.resolver.resolve_trait_ref(trait_ref, span)?;
                Some(
                    (!matches!(resolved.trait_id, TraitId::Std(trait_id) if trait_id.is_marker()))
                        .then(|| self.selected_proof(trait_ref, span)),
                )
            })
            .collect()
    }
}
