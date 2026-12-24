//! The crate rustc has analysed, declared: its modules in the order they are resolved in, and
//! the items of the crates it links, named before anything is resolved.

use std::cell::{Cell, OnceCell, RefCell};
use std::collections::{BTreeMap, BTreeSet};
use std::rc::Rc;

use rustc_data_structures::fx::FxHashMap;
use rustc_hir::def::DefKind;
use rustc_hir::def_id::{CRATE_DEF_ID, LocalDefId};
use rustc_hir::definitions::DisambiguatedDefPathData;
use rustc_middle::ty::TyCtxt;
use rydshift_ir::call::TypeIdentity;
use rydshift_ir::link::{ItemPath, LinkedParts};
use rydshift_ir::symbol::{ModuleId, SymbolId, SymbolTable};
use rydshift_ir::translation::Translation;

use super::deferred::Errors;
use super::spans::SpanTable;
use super::{Resolver, local_crate_key};
use super::{host, items, types};

/// The path of a module from the crate root: the name of each module it is in, and its own. A
/// module declared inside an item, as a method of an impl, which no path names, is one segment of
/// the module the item is in, the translation's own prefix and then each item between and the
/// module itself (`within`), so no name of the program's is it and no two such modules are one.
pub(in crate::resolve) fn module_path(tcx: TyCtxt<'_>, module: LocalDefId) -> Vec<String> {
    let mut ancestors: Vec<LocalDefId> =
        std::iter::successors(Some(module), |current| tcx.opt_local_parent(*current))
            .take_while(|current| *current != CRATE_DEF_ID)
            .collect();
    ancestors.reverse();
    let mut path = Vec::new();
    let mut between: Vec<String> = Vec::new();
    for ancestor in ancestors {
        let key = tcx.def_key(ancestor.to_def_id()).disambiguated_data;
        if tcx.def_kind(ancestor) != DefKind::Mod {
            between.push(within(key));
        } else if between.is_empty() {
            path.push(key.data.to_string());
        } else {
            between.push(within(key));
            path.push(format!("__rydshift_{}", between.join("_")));
            between.clear();
        }
    }
    path
}

/// One item a module is declared within: a name by its length and itself, so none runs into the
/// next, or what the item is where it has none, and then its disambiguator where it has one.
fn within(key: DisambiguatedDefPathData) -> String {
    match key.data.get_opt_name() {
        Some(name) if key.disambiguator == 0 => format!("{}{name}", name.as_str().len()),
        Some(name) => format!("{}{name}d{}", name.as_str().len(), key.disambiguator),
        None => format!(
            "{}{}",
            format!("{:?}", key.data).to_lowercase(),
            key.disambiguator
        ),
    }
}

/// Names the modules and items of the crate rustc has analysed, in the order the modules are
/// resolved in. Nothing is resolved yet. The items of `linked` keep the ids they were given.
pub fn declare_crate(
    tcx: TyCtxt<'_>,
    linked: Vec<LinkedParts>,
    errors: Errors,
    absent: BTreeSet<ItemPath>,
    translation: Translation,
    unnamed: Option<Rc<RefCell<Vec<String>>>>,
) -> (Resolver<'_>, Vec<LocalDefId>) {
    let root = CRATE_DEF_ID;
    let mut module_defs: Vec<LocalDefId> = vec![root];
    module_defs.extend(
        tcx.hir_crate_items(())
            .definitions()
            .filter(|def_id| *def_id != root && tcx.def_kind(*def_id) == DefKind::Mod),
    );
    module_defs.sort_by_key(|module| module_path(tcx, *module));
    let own = local_crate_key(tcx);
    let mut symbols = SymbolTable::new(own);
    let mut keys = FxHashMap::default();
    let mut linked_crates = Vec::with_capacity(linked.len());
    let mut linked_by_key = FxHashMap::default();
    let mut linked_failures = BTreeMap::new();
    let mut linked_failure_list = Vec::new();
    let mut linked_island_only = BTreeSet::new();
    let mut linked_instances: BTreeMap<SymbolId, BTreeSet<TypeIdentity>> = BTreeMap::new();
    let mut linked_threads = BTreeSet::new();
    let mut linked_addresses = false;
    let mut linked_links = BTreeMap::new();
    let mut linked_templates = Vec::new();
    let mut linked_identities = Vec::new();
    for parts in linked {
        symbols.link(parts.linked.key, parts.symbols);
        keys.extend(parts.keys);
        linked_templates.extend(parts.identity_templates);
        linked_identities.extend(parts.composed_identities);
        linked_by_key.insert(parts.linked.key, linked_crates.len());
        if parts.island_threads {
            linked_threads.insert(parts.linked.key);
        }
        linked_addresses = linked_addresses || parts.makes_addresses;
        linked_links.insert(parts.linked.key, parts.links.into_iter().collect());
        linked_crates.push(parts.linked);
        linked_island_only.extend(parts.island_only);
        for (function, instances) in parts.island_instances {
            linked_instances
                .entry(function)
                .or_default()
                .extend(instances);
        }
        for failure in parts.failures {
            let index = linked_failure_list.len();
            linked_failures.extend(failure.symbols.iter().map(|symbol| (*symbol, index)));
            linked_failure_list.push(failure);
        }
    }
    let module_ids = module_defs
        .iter()
        .enumerate()
        .map(|(index, module)| (*module, ModuleId { krate: own, index }))
        .collect();
    let resolver = Resolver {
        tcx,
        set_aside: BTreeSet::new(),
        reach: host::Reach {
            backend: String::new(),
            hosts: BTreeSet::new(),
            expresses: BTreeSet::new(),
            layouts: rydshift_ir::backend::LayoutHanding::Whole,
        },
        islands: BTreeMap::new(),
        constructors: RefCell::default(),
        opaque: BTreeMap::new(),
        spans: RefCell::new(SpanTable::new(own)),
        symbols: RefCell::new(symbols),
        symbol_ids: RefCell::default(),
        def_ids: RefCell::default(),
        linked: keys,
        linked_crates,
        module_ids,
        current: Cell::new(None),
        owner: Cell::new(None),
        charged: Cell::new(None),
        following: Cell::new(None),
        failed_modules: RefCell::default(),
        failure: Cell::new(None),
        alternatives: Cell::new(0),
        errors,
        deferred: RefCell::default(),
        linked_failures,
        linked_failure_list,
        linked_island_only,
        linked_instances,
        island_run: RefCell::default(),
        linked_threads,
        makes_addresses: Cell::new(linked_addresses),
        linked_links,
        absent,
        layout_demands: RefCell::default(),
        relayed: OnceCell::new(),
        proved: RefCell::default(),
        settling: Cell::new(None),
        reported: Cell::new(0),
        rebuilt_needs: RefCell::default(),
        rebuilt_requirements: RefCell::default(),
        identity_templates: RefCell::default(),
        linked_templates,
        linked_identities,
        host_items: RefCell::default(),
        translation,
        unnamed,
        island_values: RefCell::default(),
        attribute_settings: RefCell::default(),
        integer_sites: RefCell::default(),
        evaluated: RefCell::default(),
        computed: RefCell::default(),
        adt_projections: RefCell::default(),
        adt_contents: RefCell::default(),
        recorded_contents: RefCell::default(),
        recorded_projections: RefCell::default(),
        island_proofs: RefCell::default(),
        coroutines: types::coroutine::Coroutines::default(),
        quiet: Cell::new(false),
        pinning: Cell::new(false),
        crossing_closures: RefCell::default(),
        closure_spans: RefCell::default(),
        valued_owners: RefCell::default(),
        plain_values: RefCell::default(),
        address_readers: RefCell::default(),
        messages_walked: Cell::new(false),
        linked_crossing: RefCell::default(),
        messages_owner: Cell::new(None),
        bodies: RefCell::new(None),
        held: RefCell::default(),
        caches: super::caches::ResolverCaches::new(linked_by_key),
    };
    for module in &module_defs {
        resolver.current.set(resolver.module_of(*module));
        items::declare_items(&resolver, *module);
    }
    resolver.current.set(None);
    (resolver, module_defs)
}
