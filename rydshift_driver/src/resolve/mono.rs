//! The instances rustc monomorphizes of the crate's generic code.

use rustc_hir::def::DefKind;
use rustc_hir::def_id::DefId;
use rustc_middle::mono::MonoItem;
use rustc_middle::traits::ImplSource;
use rustc_middle::ty::{EarlyBinder, GenericArgsRef, TyCtxt, TypingEnv, Unnormalized};

use super::Resolver;

/// The arguments of each instance rustc makes of `root`, an item a body is checked in: its own
/// arguments of those of each function it monomorphizes that is written in it, closures among
/// them.
pub(in crate::resolve) fn root_instances<'tcx>(
    tcx: TyCtxt<'tcx>,
    root: DefId,
) -> Vec<GenericArgsRef<'tcx>> {
    // rustc's monomorphization stops the session at an error already reported, which the build
    // fails of anyway.
    if tcx.dcx().has_errors().is_some() {
        return Vec::new();
    }
    let count = tcx.generics_of(root).count();
    let mut found: Vec<GenericArgsRef<'tcx>> = Vec::new();
    for unit in tcx.collect_and_partition_mono_items(()).codegen_units {
        for item in unit.items().keys() {
            let MonoItem::Fn(instance) = item else {
                continue;
            };
            if tcx.typeck_root_def_id(instance.def_id()) != root {
                continue;
            }
            let Some(own) = instance.args.get(..count) else {
                continue;
            };
            let own = tcx.mk_args(own);
            if !found.contains(&own) {
                found.push(own);
            }
        }
    }
    found
}

/// How many impls deep a bound of an instance is followed to an impl only the island runs.
const ISLAND_BOUND_DEPTH: u8 = 32;

impl<'tcx> Resolver<'tcx> {
    /// Whether only island code makes the instance of `item` at `arguments`: a bound of it is
    /// answered by an impl only the island runs, which translated code making the instance
    /// would reach, and so keep translated.
    pub(in crate::resolve) fn made_by_island_only(
        &self,
        item: DefId,
        arguments: GenericArgsRef<'tcx>,
    ) -> bool {
        self.island_bound(item, arguments, ISLAND_BOUND_DEPTH)
    }

    fn island_bound(&self, item: DefId, arguments: GenericArgsRef<'tcx>, depth: u8) -> bool {
        let tcx = self.tcx;
        let Some(depth) = depth.checked_sub(1) else {
            return false;
        };
        let env = TypingEnv::fully_monomorphized();
        tcx.param_env(item).caller_bounds().any(|clause| {
            let Some(bound) = EarlyBinder::bind(tcx, clause)
                .instantiate(tcx, arguments)
                .skip_normalization()
                .as_trait_clause()
            else {
                return false;
            };
            let trait_ref = tcx.instantiate_bound_regions_with_erased(bound).trait_ref;
            // A bound of an instance rustc made normalizes; one that did not would keep it.
            let Ok(trait_ref) =
                tcx.try_normalize_erasing_regions(env, Unnormalized::new_wip(trait_ref))
            else {
                return false;
            };
            // A bound no impl of the program's answers runs nothing of the island's.
            let Ok(ImplSource::UserDefined(selected)) =
                tcx.codegen_select_candidate(env.as_query_input(trait_ref))
            else {
                return false;
            };
            self.only_the_island_runs(selected.impl_def_id)
                || self.island_bound(selected.impl_def_id, selected.args, depth)
        })
    }

    /// Whether `implementation` is a trait impl only the island runs: it has methods, and every
    /// one of them is set aside without being an island function, which translated code calls.
    pub(in crate::resolve) fn only_the_island_runs(&self, implementation: DefId) -> bool {
        let tcx = self.tcx;
        if tcx.impl_opt_trait_ref(implementation).is_none() {
            return false;
        }
        let mut methods = tcx
            .associated_item_def_ids(implementation)
            .iter()
            .filter(|associated| tcx.def_kind(**associated) == DefKind::AssocFn)
            .peekable();
        methods.peek().is_some()
            && methods.all(|method| self.is_set_aside(*method) && self.island(*method).is_none())
    }
}
