//! The impls that generic code reaches through a bound, or through a trait object's vtable: those
//! of the bound's trait whose type and whose trait's arguments may be the bound's.

use std::collections::BTreeSet;

use rustc_data_structures::fx::FxHashMap;
use rustc_hir::def::DefKind;
use rustc_hir::def_id::DefId;
use rustc_middle::ty::fast_reject::{DeepRejectCtxt, SimplifiedType, TreatParams, simplify_type};
use rustc_middle::ty::{TraitRef, Ty, TyCtxt, TypingEnv};
use rydshift_ir::island::classification::Owner;

use super::implied::implied;
use crate::resolve::Resolver;
use crate::resolve::selection::SelectedImpl;

/// `ty` as rustc simplifies it to find an impl for it. `None` where it may be any type.
pub(super) fn simplified<'tcx>(tcx: TyCtxt<'tcx>, ty: Ty<'tcx>) -> Option<SimplifiedType> {
    simplify_type(tcx, ty, TreatParams::InstantiateWithInfer)
}

/// Whether `implementation` may be the impl that answers `bound`: each impl of one trait for a
/// type, as `PartialEq<Value>` for `&str` beside `PartialEq<&str>`, answers only its own
/// arguments. A type parameter of either may be any type.
pub(super) fn may_answer<'tcx>(
    tcx: TyCtxt<'tcx>,
    implementation: DefId,
    bound: TraitRef<'tcx>,
) -> bool {
    tcx.impl_opt_trait_ref(implementation)
        .is_some_and(|implemented| {
            let implemented = implemented.skip_binder();
            implemented.def_id == bound.def_id
                && DeepRejectCtxt::relate_infer_infer(tcx)
                    .args_may_unify(bound.args, implemented.args)
        })
}

/// Whether `bound` holds by an impl that only an island runs, or requires one
/// that does: translated code has no such impl, so none of it calls what asks for the bound.
pub(in crate::resolve) fn only_an_island_meets<'tcx>(
    resolver: &Resolver<'tcx>,
    typing_env: TypingEnv<'tcx>,
    bound: TraitRef<'tcx>,
) -> bool {
    if !resolver.has_island_only() {
        return false;
    }
    let tcx = resolver.tcx;
    implied(resolver, typing_env, bound)
        .into_iter()
        .any(|required| {
            let Some(SelectedImpl::Impl { impl_id, .. }) =
                resolver.select_impl(typing_env, required)
            else {
                return false;
            };
            tcx.associated_item_def_ids(impl_id)
                .iter()
                .filter(|item| tcx.def_kind(**item) == DefKind::AssocFn)
                .filter_map(|item| resolver.symbol_of(*item))
                .any(|symbol| resolver.only_an_island_runs(symbol))
        })
}

/// Each bound that what the crate's bodies call requires of a type, with what requires it.
#[derive(Clone, Default)]
pub(super) struct Required<'tcx> {
    bounds: FxHashMap<DefId, FxHashMap<SimplifiedType, FxHashMap<TraitRef<'tcx>, BTreeSet<Owner>>>>,
}

impl<'tcx> Required<'tcx> {
    /// Records that `by` requires `bound`.
    pub(super) fn add(&mut self, tcx: TyCtxt<'tcx>, bound: TraitRef<'tcx>, by: Owner) {
        if let Some(ty) = simplified(tcx, bound.self_ty()) {
            self.bounds
                .entry(bound.def_id)
                .or_default()
                .entry(ty)
                .or_default()
                .entry(bound)
                .or_default()
                .insert(by);
        }
    }

    /// What requires a bound that `implementation`, an impl of the trait `of`, may answer.
    pub(super) fn answered_by(
        &self,
        tcx: TyCtxt<'tcx>,
        implementation: DefId,
        of: DefId,
    ) -> BTreeSet<Owner> {
        let Some(bounds) = self.bounds.get(&of) else {
            return BTreeSet::new();
        };
        let ty = tcx
            .type_of(implementation)
            .instantiate_identity()
            .skip_normalization();
        match simplified(tcx, ty) {
            Some(ty) => bounds.get(&ty).into_iter().flatten().collect::<Vec<_>>(),
            None => bounds.values().flatten().collect(),
        }
        .into_iter()
        .filter(|(bound, _)| may_answer(tcx, implementation, **bound))
        .flat_map(|(_, owners)| owners)
        .copied()
        .collect()
    }
}
