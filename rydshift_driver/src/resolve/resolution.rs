//! The crate's resolution: every module it translates, in the IR, with what the crates that
//! link it need of it.

use std::collections::{BTreeMap, BTreeSet};

use rustc_hir::def_id::{CRATE_DEF_ID, LOCAL_CRATE, LocalDefId};
use rustc_span::ErrorGuaranteed;
use rydshift_ir::call::TypeIdentity;
use rydshift_ir::capacity::CapacityReads;
use rydshift_ir::decisions::Decisions;
use rydshift_ir::host::web::workers::ClosureInstances;
use rydshift_ir::island::home::{IslandHome, SharedObject};
use rydshift_ir::layout::IdentityEntry;
use rydshift_ir::link::{Failure, ItemKey, ItemPath, PortableNeed, PortableTemplate, PortableType};
use rydshift_ir::reach::instances::retain_generated_instances;
use rydshift_ir::reexport::Reexports;
use rydshift_ir::symbol::SymbolId;
use rydshift_ir::{Crate, CrateKind, Entry, Module, Origin, TargetFamily};

use super::body::proofs::bounds::termination;
use super::classify::crossing::proxies::adapters::objects::{
    HOLDS_PREFIX, SHARES_PREFIX, registered_key,
};
use super::classify::crossing::proxies::values::is_values_module;
use super::declared::module_path;
use super::deferred::Errors;
use super::layouts::add_entry;
use super::spans::SpanTable;
use super::{Resolver, item_key, item_path, items, local_crate_key, target};

/// What resolving a crate produces: the modules that resolved completely, and whether any
/// did not.
pub struct Resolution {
    pub krate: Crate,
    /// What wrote out its bodies as each item resolved, where they were written out.
    pub bodies: Option<rydshift_ir::link::BodyWriter>,
    pub spans: SpanTable,
    pub failure: Option<ErrorGuaranteed>,
    /// The key of each item of the crate, by which the crates that use it find it.
    pub keys: Vec<(ItemKey, SymbolId)>,
    /// What cannot be translated in a dependency, kept with its items.
    pub failures: Vec<Failure>,
    /// The items that cannot be translated, and every item declared in one.
    pub absent: Vec<ItemPath>,
    /// The types each function and impl of the crate needs the layouts of, for the crates
    /// that call them.
    pub needs: Vec<(SymbolId, Vec<PortableNeed>)>,
    /// The types each call of each of the crate's traits' methods hands the layouts of.
    pub requirements: Vec<(SymbolId, Vec<PortableNeed>)>,
    /// The types each function of the crate is handed the message codecs of.
    pub codec_needs: Vec<(SymbolId, Vec<PortableType>)>,
    /// The composed types of the crate's items' generics whose identities generic code reads.
    pub identity_templates: Vec<PortableTemplate>,
    /// rustc's identity of each instance of a composed type the crate's own code instantiates.
    pub composed_identities: Vec<IdentityEntry>,
}

/// Resolves the items the crate translates.
pub fn resolve_crate<'tcx>(
    resolver: Resolver<'tcx>,
    module_defs: &[LocalDefId],
    origin: Origin,
    payloads: &[(SymbolId, TypeIdentity)],
) -> Resolution {
    let tcx = resolver.tcx;
    let root = CRATE_DEF_ID;
    resolver.read_host_attributes();
    resolver.read_translation();
    let mut modules: Vec<Module> = Vec::new();
    for module in module_defs {
        let Some(id) = resolver.module_of(*module) else {
            continue;
        };
        resolver.current.set(Some(id));
        resolver.caches.resolved_types.borrow_mut().clear();
        modules.push(Module {
            id,
            path: module_path(tcx, *module),
            items: items::resolve_items(&resolver, *module),
            computed: resolver.computed.take(),
            reexports: Reexports::default(),
        });
    }
    resolver.current.set(resolver.module_of(root));
    resolver.resolve_reexports(module_defs, &mut modules, &origin);
    let held = resolver.held.take();
    let bodies = resolver.bodies.take();
    let crate_wide = resolver.crate_decided();
    let items: Vec<_> = resolver
        .symbol_ids
        .borrow()
        .iter()
        .filter_map(|(def, symbol)| {
            Some((*symbol, resolver.decided_at(def.as_local()?, &crate_wide)?))
        })
        .collect();
    let decisions = Decisions::new(crate_wide, items);
    let kind = match tcx.entry_fn(()) {
        Some((main, _)) => {
            let symbol = resolver.symbol_of(main);
            if symbol.is_none() {
                resolver.error(
                    tcx.def_span(main),
                    "rydshift: the entry function is not an item",
                );
            }
            // Either failure is reported where `main` is.
            let entry = symbol
                .zip(termination(&resolver, main))
                .map(|(symbol, termination)| Entry {
                    symbol,
                    termination,
                });
            CrateKind::Binary { entry }
        }
        None => CrateKind::Library,
    };
    // Before the layouts settle, as the call of each instance a closure is registered for
    // demands the layouts it hands.
    resolver.record_hidden_closures();
    let (closure_instances, linked_closure_instances) = resolver.crossing_instances();
    let closure_instances = ClosureInstances::with_captured(closure_instances, &modules, &held);
    let value_instances = resolver.value_instances();
    let linked_value_instances = resolver.linked_value_instances();
    let island_payloads = resolver.island_payloads(payloads);
    let island_proofs = resolver.island_proofs.take().proofs;
    let island_objects = shared_objects(&resolver);
    let settled = resolver.settle_layouts();
    resolver.refuse_late_closures(&closure_instances, &linked_closure_instances);
    let identities = resolver.settle_identities();
    let mut composed_identities = BTreeMap::new();
    for entry in identities
        .entries
        .iter()
        .chain(&resolver.linked_identities)
        .cloned()
    {
        add_entry(&mut composed_identities, entry);
    }
    let failures = match resolver.errors {
        Errors::Deferred => resolver.settle_failures(&mut modules, &held),
        Errors::Reported => {
            resolver.reject_linked_failures(&modules, &held);
            Vec::new()
        }
    };
    resolver.leave_out_dependents(&modules, &held);
    let failed = resolver.failed_modules.borrow().clone();
    modules.retain(|module| !failed.contains(&module.id));
    let capacity = CapacityReads::of(&mut modules).with(held.capacity());
    let keys = resolver
        .symbol_ids
        .borrow()
        .iter()
        .map(|(def_id, symbol)| (item_key(tcx, *def_id), *symbol))
        .collect();
    let failed: BTreeSet<SymbolId> = failures
        .iter()
        .flat_map(|failure| failure.symbols.iter().copied())
        .collect();
    let absent = resolver
        .symbol_ids
        .borrow()
        .iter()
        .filter(|(_, symbol)| failed.contains(symbol))
        .map(|(def_id, _)| item_path(tcx, *def_id))
        .collect();
    let failure = resolver.failure.get();
    let program = resolver.program();
    let integer_sites = resolver.integer_sites.take().into_iter().collect();
    let std_source = super::std_locations::resolve(&resolver);
    let payload_identities = super::std_locations::payload_identities(&resolver);
    let crossing_closures = resolver.crossing_closure_spans();
    let plain_values = resolver.plain_value_spans();
    let spans = resolver.spans.into_inner();
    let source_files = spans.source_files().to_vec();
    let mut krate = Crate {
        name: tcx.crate_name(LOCAL_CRATE).to_string(),
        key: local_crate_key(tcx),
        source_files,
        std_source,
        payload_identities,
        composed_identities: composed_identities.into_values().collect(),
        origin,
        island: IslandHome::None,
        island_payloads,
        island_proofs,
        island_objects,
        kind,
        decisions,
        program,
        integer_sites,
        target_family: if tcx
            .sess
            .target
            .families
            .iter()
            .any(|family| family == "unix")
        {
            TargetFamily::Unix
        } else {
            TargetFamily::Other
        },
        table_group: target::table_group(tcx),
        modules,
        capacity,
        held,
        linked: resolver.linked_crates,
        symbols: resolver.symbols.into_inner(),
        layouts: settled.layouts,
        crossing_closures,
        plain_values,
        closure_instances,
        value_instances,
        linked_closure_instances,
        linked_value_instances,
    };
    retain_generated_instances(&mut krate);
    Resolution {
        bodies,
        failure,
        keys,
        failures,
        absent,
        needs: settled.needs,
        requirements: settled.requirements,
        codec_needs: settled.codec_needs,
        identity_templates: identities.templates,
        composed_identities: identities.entries,
        krate,
        spans,
    }
}

/// Each trait object whose allocations cross to the crate's island (`adapters/objects.rs`), in
/// the order of their keys.
fn shared_objects(resolver: &Resolver<'_>) -> Vec<SharedObject> {
    let tcx = resolver.tcx;
    let mut shares: BTreeMap<String, SymbolId> = BTreeMap::new();
    let mut registers: BTreeMap<String, SymbolId> = BTreeMap::new();
    let mut holds: BTreeMap<String, SymbolId> = BTreeMap::new();
    for def in tcx.hir_crate_items(()).definitions() {
        let in_values = tcx
            .opt_local_parent(def)
            .is_some_and(|parent| is_values_module(tcx, parent));
        if !in_values || tcx.def_kind(def) != rustc_hir::def::DefKind::Fn {
            continue;
        }
        let name = tcx.item_name(def.to_def_id()).to_string();
        let Some(symbol) = resolver.symbol_of(def.to_def_id()) else {
            continue;
        };
        if let Some(key) = name.strip_prefix(SHARES_PREFIX) {
            shares.insert(key.to_owned(), symbol);
        } else if let Some(key) = registered_key(&name) {
            registers.insert(key.to_owned(), symbol);
        } else if let Some(key) = name.strip_prefix(HOLDS_PREFIX) {
            holds.insert(key.to_owned(), symbol);
        }
    }
    shares
        .into_iter()
        .filter_map(|(key, shares)| {
            Some(SharedObject {
                shares,
                registers: *registers.get(&key)?,
                holds: *holds.get(&key)?,
            })
        })
        .collect()
}
