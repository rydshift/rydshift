//! The instances rustc monomorphizes of the crate's generic code.

use rustc_data_structures::fx::{FxHashMap, FxHashSet};
use rustc_hir::def::DefKind;
use rustc_hir::def_id::DefId;
use rustc_middle::mono::MonoItem;
use rustc_middle::traits::ImplSource;
use rustc_middle::ty::{EarlyBinder, GenericArgsRef, TypingEnv, Unnormalized};

use super::Resolver;
use super::generics::associated_bounds;
use super::selection::SelectedImpl;

impl<'tcx> Resolver<'tcx> {
    /// The arguments of each instance rustc makes of `root`, an item a body is checked in,
    /// indexed once per crate from `collect_and_partition_mono_items(())`.
    pub(in crate::resolve) fn root_instances(&self, root: DefId) -> Vec<GenericArgsRef<'tcx>> {
        let index = self.caches.mono_by_root.get_or_init(|| {
            let tcx = self.tcx;
            if tcx.dcx().has_errors().is_some() {
                return FxHashMap::default();
            }
            let mut by_root: FxHashMap<DefId, Vec<GenericArgsRef<'tcx>>> = FxHashMap::default();
            let mut seen: FxHashMap<DefId, FxHashSet<GenericArgsRef<'tcx>>> = FxHashMap::default();
            for unit in tcx.collect_and_partition_mono_items(()).codegen_units {
                for item in unit.items().keys() {
                    let MonoItem::Fn(instance) = item else {
                        continue;
                    };
                    let owner = tcx.typeck_root_def_id(instance.def_id());
                    let count = tcx.generics_of(owner).count();
                    let Some(own) = instance.args.get(..count) else {
                        continue;
                    };
                    let own = tcx.mk_args(own);
                    if seen.entry(owner).or_default().insert(own) {
                        by_root.entry(owner).or_default().push(own);
                    }
                }
            }
            by_root
        });
        index.get(&root).cloned().unwrap_or_default()
    }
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
    /// one of them is set aside without being an island function, which translated code calls;
    /// or the impl of a supertrait for its type is one, or of a bound of an associated type for
    /// what it gives, whose record its own holds. Whatever reaches the impl through its trait
    /// reaches those methods too (`classify::implied`).
    pub(in crate::resolve) fn only_the_island_runs(&self, implementation: DefId) -> bool {
        if self.set_aside.is_empty() {
            return false;
        }
        if let Some(known) = self.caches.island_only_impls.borrow().get(&implementation) {
            return *known;
        }
        let runs = self.island_runs(implementation, ISLAND_BOUND_DEPTH);
        self.caches
            .island_only_impls
            .borrow_mut()
            .insert(implementation, runs);
        runs
    }

    fn island_runs(&self, implementation: DefId, depth: u8) -> bool {
        let tcx = self.tcx;
        let Some(implemented) = tcx.impl_opt_trait_ref(implementation) else {
            return false;
        };
        let mut methods = tcx
            .associated_item_def_ids(implementation)
            .iter()
            .filter(|associated| tcx.def_kind(**associated) == DefKind::AssocFn)
            .peekable();
        if methods.peek().is_some()
            && methods.all(|method| self.is_set_aside(*method) && self.island(*method).is_none())
        {
            return true;
        }
        let Some(depth) = depth.checked_sub(1) else {
            return false;
        };
        let implemented = implemented.instantiate_identity().skip_normalization();
        let env = TypingEnv::non_body_analysis(tcx, implementation);
        self.clauses(implemented.def_id, implemented.args)
            .into_iter()
            .filter_map(|clause| clause.as_trait_clause())
            .map(|bound| tcx.instantiate_bound_regions_with_erased(bound).trait_ref)
            .filter(|supertrait| {
                supertrait.def_id != implemented.def_id
                    && supertrait.self_ty() == implemented.self_ty()
            })
            .chain(associated_bounds(tcx, implemented))
            .any(|bound| {
                // A bound of an impl rustc accepted normalizes; one that did not keeps it.
                let Ok(bound) =
                    tcx.try_normalize_erasing_regions(env, Unnormalized::new_wip(bound))
                else {
                    return false;
                };
                // A bound no impl of the program's answers holds nothing of the island's.
                match self.select_impl(env, bound) {
                    Some(SelectedImpl::Impl { impl_id, .. }) => self.island_runs(impl_id, depth),
                    Some(
                        SelectedImpl::Builtin { .. }
                        | SelectedImpl::Enclosing
                        | SelectedImpl::Vtable,
                    )
                    | None => false,
                }
            })
    }
}
