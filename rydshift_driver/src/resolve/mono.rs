//! The instances rustc monomorphizes of the crate's generic code.

use rustc_data_structures::fx::{FxHashMap, FxHashSet, FxIndexMap};
use rustc_hir::def::DefKind;
use rustc_hir::def_id::DefId;
use rustc_middle::mono::{CollectionMode, MonoItem};
use rustc_middle::traits::ImplSource;
use rustc_middle::ty::print::{with_crate_prefix, with_no_trimmed_paths};
use rustc_middle::ty::{EarlyBinder, GenericArgsRef, Instance, TypingEnv, Unnormalized};
use rydshift_ir::call::TypeIdentity;
use rydshift_ir::symbol::SymbolId;

use super::Resolver;
use super::associated_bounds::Bounded;
use super::selection::SelectedImpl;

/// An instance rustc makes of an item a body is checked in.
#[derive(Clone)]
pub(in crate::resolve) struct Made<'tcx> {
    pub(in crate::resolve) arguments: GenericArgsRef<'tcx>,
    /// The other items whose code names it, each a body is checked in.
    pub(in crate::resolve) makers: Vec<DefId>,
}

/// Every instance rustc makes, by the item it is of.
pub(super) type MadeByRoot<'tcx> = FxHashMap<DefId, Vec<Made<'tcx>>>;

impl<'tcx> Resolver<'tcx> {
    /// The arguments of each instance rustc makes of `root`, an item a body is checked in.
    pub(in crate::resolve) fn root_instances(&self, root: DefId) -> Vec<GenericArgsRef<'tcx>> {
        self.made_by_root()
            .get(&root)
            .into_iter()
            .flatten()
            .map(|made| made.arguments)
            .collect()
    }

    /// Each linked crate's generic item the crate makes instances of, with their arguments.
    pub(in crate::resolve) fn linked_generic_instances(
        &self,
    ) -> Vec<(DefId, Vec<GenericArgsRef<'tcx>>)> {
        let tcx = self.tcx;
        let mut linked: Vec<(DefId, Vec<GenericArgsRef<'tcx>>)> = self
            .made_by_root()
            .iter()
            .filter(|(root, _)| {
                !root.is_local() && tcx.generics_of(**root).requires_monomorphization(tcx)
            })
            .map(|(root, made)| (*root, made.iter().map(|made| made.arguments).collect()))
            .collect();
        linked.sort_by_key(|(root, _)| tcx.def_path_hash(*root));
        linked
    }

    /// Each instance rustc makes of `root`, in the order of what rustc prints of its arguments,
    /// which is the same in every session that analyses the crate.
    pub(in crate::resolve) fn made_instances(&self, root: DefId) -> Vec<Made<'tcx>> {
        let mut made = self.made_by_root().get(&root).cloned().unwrap_or_default();
        made.sort_by_cached_key(|made| {
            with_no_trimmed_paths!(with_crate_prefix!(
                made.arguments
                    .iter()
                    .map(|argument| argument.to_string())
                    .collect::<Vec<String>>()
            ))
        });
        made
    }

    /// Which instance of `item` the one at `arguments` is, in every crate of the build.
    pub(in crate::resolve) fn instance_identity(
        &self,
        item: DefId,
        arguments: GenericArgsRef<'tcx>,
    ) -> TypeIdentity {
        let function = self
            .tcx
            .type_of(item)
            .instantiate(self.tcx, arguments)
            .skip_normalization();
        TypeIdentity(self.tcx.type_id_hash(function).as_u128())
    }

    /// Each instance this crate makes of a linked crate's generic island function that crate has
    /// no export of, with the function.
    pub(in crate::resolve) fn unlisted_instances(&self) -> Vec<(SymbolId, Made<'tcx>)> {
        if self.linked_instances.is_empty() {
            return Vec::new();
        }
        let mut unlisted: Vec<(SymbolId, Made<'tcx>)> = self
            .made_by_root()
            .iter()
            .filter(|(item, _)| !item.is_local())
            .filter_map(|(item, made)| {
                let function = self.symbol_of(*item)?;
                let listed = self.linked_instances.get(&function)?;
                let made = made
                    .iter()
                    .filter(|made| !listed.contains(&self.instance_identity(*item, made.arguments)))
                    .map(|made| (function, made.clone()))
                    .collect::<Vec<_>>();
                Some(made)
            })
            .flatten()
            .collect();
        unlisted.sort_by_key(|(function, _)| *function);
        unlisted
    }

    /// Every instance rustc makes, indexed once per crate from
    /// `collect_and_partition_mono_items(())`.
    fn made_by_root(&self) -> &MadeByRoot<'tcx> {
        self.caches.mono_by_root.get_or_init(|| {
            let tcx = self.tcx;
            if tcx.dcx().has_errors().is_some() {
                return FxHashMap::default();
            }
            let mut by_root: FxHashMap<DefId, FxIndexMap<GenericArgsRef<'tcx>, Vec<DefId>>> =
                FxHashMap::default();
            // The item an instance is of, or of the one a closure is written in, and its
            // arguments.
            let of_root = |instance: Instance<'tcx>| {
                let root = tcx.typeck_root_def_id(instance.def_id());
                let own = instance.args.get(..tcx.generics_of(root).count())?;
                Some((root, tcx.mk_args(own)))
            };
            for unit in tcx.collect_and_partition_mono_items(()).codegen_units {
                for item in unit.items().keys() {
                    let MonoItem::Fn(instance) = item else {
                        continue;
                    };
                    let Some((root, own)) = of_root(*instance) else {
                        continue;
                    };
                    by_root.entry(root).or_default().entry(own).or_default();
                    // What rustc could not list of an instance it made is listed by no body.
                    let Ok((used, _)) =
                        tcx.items_of_instance((*instance, CollectionMode::UsedItems))
                    else {
                        continue;
                    };
                    for named in used {
                        if let MonoItem::Fn(named) = named.node
                            && let Some((of, own)) = of_root(named)
                            && of != root
                        {
                            let makers = by_root.entry(of).or_default().entry(own).or_default();
                            if !makers.contains(&root) {
                                makers.push(root);
                            }
                        }
                    }
                }
            }
            by_root
                .into_iter()
                .map(|(root, made)| {
                    let made = made
                        .into_iter()
                        .map(|(arguments, makers)| Made { arguments, makers })
                        .collect();
                    (root, made)
                })
                .collect()
        })
    }
}

impl<'tcx> Resolver<'tcx> {
    /// Whether only island code makes the instance of `item` at `arguments`: a bound of it is
    /// answered by an impl only the island runs, which translated code making the instance
    /// would reach, and so keep translated.
    pub(in crate::resolve) fn made_by_island_only(
        &self,
        item: DefId,
        arguments: GenericArgsRef<'tcx>,
    ) -> bool {
        let mut seen: FxHashSet<(DefId, GenericArgsRef<'tcx>)> = FxHashSet::default();
        let mut pending = vec![(item, arguments)];
        while let Some((item, arguments)) = pending.pop() {
            if !seen.insert((item, arguments)) {
                continue;
            }
            for (implementation, arguments) in self.answering_impls(item, arguments) {
                if self.only_the_island_runs(implementation) {
                    return true;
                }
                pending.push((implementation, arguments));
            }
        }
        false
    }

    /// The impls of the program's that answer the bounds of `item` at `arguments`, of an instance
    /// rustc made.
    fn answering_impls(
        &self,
        item: DefId,
        arguments: GenericArgsRef<'tcx>,
    ) -> Vec<(DefId, GenericArgsRef<'tcx>)> {
        let tcx = self.tcx;
        let env = TypingEnv::fully_monomorphized();
        tcx.param_env(item)
            .caller_bounds()
            .filter_map(|clause| {
                let bound = EarlyBinder::bind(tcx, clause)
                    .instantiate(tcx, arguments)
                    .skip_normalization()
                    .as_trait_clause()?;
                let trait_ref = tcx.instantiate_bound_regions_with_erased(bound).trait_ref;
                // A bound of an instance rustc made normalizes; one that did not would keep it.
                let trait_ref = tcx
                    .try_normalize_erasing_regions(env, Unnormalized::new_wip(trait_ref))
                    .ok()?;
                // A bound no impl of the program's answers runs nothing of the island's.
                match tcx.codegen_select_candidate(env.as_query_input(trait_ref)) {
                    Ok(ImplSource::UserDefined(selected)) => {
                        Some((selected.impl_def_id, selected.args))
                    }
                    Ok(ImplSource::Param(_) | ImplSource::Builtin(..)) | Err(_) => None,
                }
            })
            .collect()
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
        let mut seen: FxHashSet<DefId> = FxHashSet::default();
        let mut pending = vec![implementation];
        while let Some(reached) = pending.pop() {
            if !seen.insert(reached) {
                continue;
            }
            let known = self
                .caches
                .island_only_impls
                .borrow()
                .get(&reached)
                .copied();
            match known {
                Some(false) => continue,
                Some(true) => {}
                None if self.island_runs_methods(reached) => {}
                None => {
                    pending.extend(self.held_impls(reached));
                    continue;
                }
            }
            self.caches
                .island_only_impls
                .borrow_mut()
                .insert(implementation, true);
            return true;
        }
        // None of what it reaches is one either.
        self.caches
            .island_only_impls
            .borrow_mut()
            .extend(seen.into_iter().map(|reached| (reached, false)));
        false
    }

    /// Whether `implementation` is of a trait and has methods, every one of them set aside and no
    /// island function.
    fn island_runs_methods(&self, implementation: DefId) -> bool {
        let tcx = self.tcx;
        let mut methods = tcx
            .associated_item_def_ids(implementation)
            .iter()
            .filter(|associated| tcx.def_kind(**associated) == DefKind::AssocFn)
            .peekable();
        tcx.impl_opt_trait_ref(implementation).is_some()
            && methods.peek().is_some()
            && methods.all(|method| self.is_set_aside(*method) && self.island(*method).is_none())
    }

    /// The impls whose records the record of `implementation`, of a trait, holds: of its
    /// supertraits for its type, and of the bounds of its associated types for what it gives.
    fn held_impls(&self, implementation: DefId) -> Vec<DefId> {
        let tcx = self.tcx;
        let Some(implemented) = tcx.impl_opt_trait_ref(implementation) else {
            return Vec::new();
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
            .map(|bound| Bounded { bound, env })
            .chain(self.associated_bounds(Bounded {
                bound: implemented,
                env,
            }))
            .filter_map(|Bounded { bound, env }| {
                // A bound of an impl rustc accepted normalizes; one that did not keeps it.
                let bound = tcx
                    .try_normalize_erasing_regions(env, Unnormalized::new_wip(bound))
                    .ok()?;
                // A bound no impl of the program's answers holds nothing of the island's.
                match self.select_impl(env, bound)? {
                    SelectedImpl::Impl { impl_id, .. } => Some(impl_id),
                    SelectedImpl::Builtin { .. }
                    | SelectedImpl::Enclosing
                    | SelectedImpl::Vtable => None,
                }
            })
            .collect()
    }
}
