//! Per-session and per-`Resolver` memoization tables for hot rustc queries (`std_path`, `std_key`,
//! the need of naming a standard function, `std_trait_def`, `core_trait_at`, `select_impl`,
//! `holds`, `requirement_caller`, `decided_for`, `resolve_type`, `closure_cloning`,
//! `type_layout`, `codec_needs_of`, `thread_local_part`, `mono::root_instances`, and MIR
//! projection templates).

use std::cell::{Cell, OnceCell, RefCell};
use std::rc::Rc;

use rustc_data_structures::fx::FxHashMap;
use rustc_hir::def_id::{CrateNum, DefId, LocalDefId};
use rustc_middle::ty::{self, GenericArgsRef, Instance, TraitRef, Ty, TypingEnv};
use rydshift_ir::decisions::Decided;
use rydshift_ir::item::RequirementCaller;
use rydshift_ir::layout::TypeLayout;
use rydshift_ir::need::Need;
use rydshift_ir::std_item::StdTrait;
use rydshift_ir::symbol::{CrateKey, SymbolId};
use rydshift_ir::types::{Cloning, Type};

use super::mono::MadeByRoot;

use super::selection::SelectedImpl;

#[derive(Default)]
struct SessionCaches {
    core_crate: Option<Option<CrateNum>>,
    std_traits: FxHashMap<StdTrait, Option<DefId>>,
    core_traits: FxHashMap<&'static str, Option<DefId>>,
    std_paths: FxHashMap<DefId, String>,
    std_keys: FxHashMap<DefId, String>,
    std_function_needs: FxHashMap<DefId, Option<Need>>,
}

thread_local! {
    static SESSION: RefCell<Option<SessionCaches>> = const { RefCell::new(None) };
}

/// RAII guard that activates a fresh `SessionCaches` for the lifetime of a `Resolver` and restores
/// the outer state when dropped (so reruns and nested tests never observe stale `DefId`s).
pub(super) struct SessionGuard {
    previous: Option<SessionCaches>,
}

impl SessionGuard {
    pub(super) fn enter() -> Self {
        let previous = SESSION.replace(Some(SessionCaches::default()));
        Self { previous }
    }
}

impl Drop for SessionGuard {
    fn drop(&mut self) {
        SESSION.replace(self.previous.take());
    }
}

pub(super) fn cached_std_path(def_id: DefId, compute: impl FnOnce() -> String) -> String {
    let hit = SESSION.with_borrow(|session| {
        session
            .as_ref()
            .and_then(|caches| caches.std_paths.get(&def_id).cloned())
    });
    if let Some(found) = hit {
        return found;
    }
    let path = compute();
    SESSION.with_borrow_mut(|session| {
        if let Some(caches) = session.as_mut() {
            caches.std_paths.insert(def_id, path.clone());
        }
    });
    path
}

pub(super) fn cached_std_key(def_id: DefId, compute: impl FnOnce() -> String) -> String {
    let hit = SESSION.with_borrow(|session| {
        session
            .as_ref()
            .and_then(|caches| caches.std_keys.get(&def_id).cloned())
    });
    if let Some(found) = hit {
        return found;
    }
    let key = compute();
    SESSION.with_borrow_mut(|session| {
        if let Some(caches) = session.as_mut() {
            caches.std_keys.insert(def_id, key.clone());
        }
    });
    key
}

/// The need of naming the standard function `def_id`, which its path and signature decide.
pub(super) fn cached_std_function_need(
    def_id: DefId,
    compute: impl FnOnce() -> Option<Need>,
) -> Option<Need> {
    let hit = SESSION.with_borrow(|session| {
        session
            .as_ref()
            .and_then(|caches| caches.std_function_needs.get(&def_id).copied())
    });
    if let Some(found) = hit {
        return found;
    }
    let need = compute();
    SESSION.with_borrow_mut(|session| {
        if let Some(caches) = session.as_mut() {
            caches.std_function_needs.insert(def_id, need);
        }
    });
    need
}

pub(super) fn cached_core_crate(compute: impl FnOnce() -> Option<CrateNum>) -> Option<CrateNum> {
    let hit = SESSION.with_borrow(|session| session.as_ref().and_then(|caches| caches.core_crate));
    if let Some(found) = hit {
        return found;
    }
    let core = compute();
    SESSION.with_borrow_mut(|session| {
        if let Some(caches) = session.as_mut() {
            caches.core_crate = Some(core);
        }
    });
    core
}

pub(super) fn cached_core_trait(
    path: &'static str,
    compute: impl FnOnce() -> Option<DefId>,
) -> Option<DefId> {
    let hit = SESSION.with_borrow(|session| {
        session
            .as_ref()
            .and_then(|caches| caches.core_traits.get(path).copied())
    });
    if let Some(found) = hit {
        return found;
    }
    let def_id = compute();
    SESSION.with_borrow_mut(|session| {
        if let Some(caches) = session.as_mut() {
            caches.core_traits.insert(path, def_id);
        }
    });
    def_id
}

pub(super) fn cached_std_trait(
    trait_id: StdTrait,
    compute: impl FnOnce() -> Option<DefId>,
) -> Option<DefId> {
    let hit = SESSION.with_borrow(|session| {
        session
            .as_ref()
            .and_then(|caches| caches.std_traits.get(&trait_id).copied())
    });
    if let Some(found) = hit {
        return found;
    }
    let def_id = compute();
    SESSION.with_borrow_mut(|session| {
        if let Some(caches) = session.as_mut() {
            caches.std_traits.insert(trait_id, def_id);
        }
    });
    def_id
}

pub(super) type TypeCacheKey<'tcx> = (Option<DefId>, Option<DefId>, bool, Ty<'tcx>);
pub(super) type MirProjectionList<'tcx> = Rc<[(DefId, GenericArgsRef<'tcx>)]>;

/// The crate's methods an instance reaches through other crates' code, each with the types its
/// own type parameters are at (`calls/framings.rs`).
pub(super) type FramedReached<'tcx> = Vec<(DefId, Vec<Ty<'tcx>>)>;

/// Per-`Resolver` caches holding `'tcx`-indexed memoization tables.
pub(super) struct ResolverCaches<'tcx> {
    /// Index from linked `CrateKey` to its position in `Resolver::linked_crates`.
    pub(super) linked_by_key: FxHashMap<CrateKey, usize>,
    /// Memoized `linked_symbol(def_id)` for external `DefId`s (keeps `symbol_ids` crate-local).
    pub(super) linked_symbols: RefCell<FxHashMap<DefId, Option<SymbolId>>>,
    /// Memoized `requirement_caller(method)`.
    pub(super) requirement_callers: RefCell<FxHashMap<DefId, RequirementCaller>>,
    /// Memoized `decided_for(def)` (populated after `read_translation`).
    pub(super) decided_for: RefCell<FxHashMap<LocalDefId, Decided>>,
    /// Whether `read_translation` has run, so `decided_for` results are stable.
    pub(super) translation_ready: Cell<bool>,
    /// Memoized `select_impl(typing_env, revealed_erased_trait_ref)`.
    pub(super) selected_impls:
        RefCell<FxHashMap<(TypingEnv<'tcx>, TraitRef<'tcx>), Option<SelectedImpl<'tcx>>>>,
    /// Memoized `holds(typing_env, revealed_erased_clause)`.
    pub(super) holds: RefCell<FxHashMap<(TypingEnv<'tcx>, ty::Clause<'tcx>), bool>>,
    /// Memoized `closure_cloning(def_id)`.
    pub(super) closure_cloning: RefCell<FxHashMap<DefId, Cloning>>,
    /// Memoized `resolve_type` keyed by `(owner, following, pinning, erased_ty)`.
    pub(super) resolved_types: RefCell<FxHashMap<TypeCacheKey<'tcx>, Type>>,
    /// Memoized `type_layout(typing_env, erased_ty)` for successful concrete layouts.
    pub(super) type_layouts: RefCell<FxHashMap<(TypingEnv<'tcx>, Ty<'tcx>), TypeLayout>>,
    /// Memoized linked `codec_needs_of(def_id)`.
    pub(super) rebuilt_codec_needs: RefCell<FxHashMap<DefId, Result<Vec<Ty<'tcx>>, String>>>,
    /// Pre-indexed `thread_local!` `LocalKey` const -> initializer `LocalDefId`.
    pub(super) thread_local_initializers: OnceCell<FxHashMap<LocalDefId, LocalDefId>>,
    /// Pre-indexed `collect_and_partition_mono_items(())` by `typeck_root_def_id`.
    pub(super) mono_by_root: OnceCell<MadeByRoot<'tcx>>,
    /// Memoized uninstantiated MIR projection `(declaration, args)` pairs per `DefId`.
    pub(super) mir_projections: RefCell<FxHashMap<DefId, MirProjectionList<'tcx>>>,
    /// Memoized `only_the_island_runs(implementation)`, which the items set aside decide.
    pub(super) island_only_impls: RefCell<FxHashMap<DefId, bool>>,
    /// The crate's methods each instance reaches through other crates' code
    /// (`calls/framings.rs`).
    pub(super) framed_reached: RefCell<FxHashMap<Instance<'tcx>, Rc<FramedReached<'tcx>>>>,
    /// The methods whose own type parameters' layouts the calls they run under hand
    /// (`ArgumentLayout::Framed`).
    pub(super) framed_members: RefCell<std::collections::BTreeSet<SymbolId>>,
    /// Keeps the thread-local `SessionCaches` alive for this `Resolver`.
    _session: SessionGuard,
}

impl<'tcx> ResolverCaches<'tcx> {
    pub(super) fn new(linked_by_key: FxHashMap<CrateKey, usize>) -> Self {
        Self {
            linked_by_key,
            linked_symbols: RefCell::default(),
            requirement_callers: RefCell::default(),
            decided_for: RefCell::default(),
            translation_ready: Cell::new(false),
            selected_impls: RefCell::default(),
            holds: RefCell::default(),
            closure_cloning: RefCell::default(),
            resolved_types: RefCell::default(),
            type_layouts: RefCell::default(),
            rebuilt_codec_needs: RefCell::default(),
            thread_local_initializers: OnceCell::new(),
            mono_by_root: OnceCell::new(),
            mir_projections: RefCell::default(),
            island_only_impls: RefCell::default(),
            framed_reached: RefCell::default(),
            framed_members: RefCell::default(),
            _session: SessionGuard::enter(),
        }
    }
}
