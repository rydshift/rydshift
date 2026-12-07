//! Classification: before any body is resolved, what each item does that an output language
//! may have no exact form for. A need is read off rustc's own types and THIR, so an item
//! that has one never has to be resolved to find it.

mod built;
pub(in crate::resolve) mod crossing;
mod forced;
mod foreign;
mod found;
mod handles;
mod home;
mod implied;
pub(crate) mod layout;
mod linked_place;
mod placement;
pub(in crate::resolve) mod scan;
mod statics;
mod through;

use std::collections::{BTreeMap, BTreeSet};

use rustc_data_structures::fx::FxHashMap;
use rustc_hir::def_id::{LOCAL_CRATE, LocalDefId};
use rydshift_ir::backend::IslandCrossing;
use rydshift_ir::island::classification::refusals::CannotCross;
use rydshift_ir::island::classification::{
    Audience, Candidate, Classification, ItemNeeds, Owner, PlatformCall, Reach, Session,
};
use rydshift_ir::island::manifest::Unit;
use rydshift_ir::island::path::Forced;
use rydshift_ir::need::NeedSite;
use rydshift_ir::symbol::{SpanId, SymbolId};

use super::Resolver;
use super::items::free_items;
use super::thread_local::ThreadLocalPart;
use built::{add_constructors, constructors};
use crossing::Crosser;
use forced::forced_items;
use foreign::foreign_imports;
use found::Found;
use handles::{
    dependency_kept, destroyed_types, destructors, handle_types, holding_types, implemented,
    sealed_types, trait_impls,
};
use home::{root_file, shared_files};
use layout::layout_facts;
use scan::scan_body;
use through::Through;

/// Finds the needs of every item of the crate, and what `forced` sets aside by name. Symbols
/// must already be declared. `crossing` is what of the build's islands decides what crosses to
/// them, where it has them. The values of each type of `seeded` stay in the island, as an
/// earlier selection found (`Selection::seeds`).
pub fn classify(
    resolver: &Resolver<'_>,
    modules: &[LocalDefId],
    forced: &Forced,
    crossing: Option<IslandCrossing>,
    seeded: &BTreeSet<SymbolId>,
) -> Classification {
    let tcx = resolver.tcx;
    let forced = forced_items(resolver, forced);
    for error in &forced.errors {
        resolver.error_unplaced(error);
    }
    let mut found = Found {
        resolver,
        sites: BTreeMap::new(),
        named: BTreeMap::new(),
        touched: BTreeMap::new(),
        mentioned: BTreeMap::new(),
        bound: FxHashMap::default(),
        bound_trait: FxHashMap::default(),
        built: BTreeMap::new(),
    };
    for module in modules {
        for def in free_items(resolver, *module) {
            found.declaration(def);
        }
    }
    let mut platform = BTreeMap::new();
    let mut island_callers = BTreeMap::new();
    let mut through = Through::new(resolver);
    for def in tcx.hir_body_owners() {
        // A binding's body is the platform's operation, and the poll and the drop of a future of
        // what Swift awaits are the runtime's: nothing of them is translated.
        let root = tcx.typeck_root_def_id(def.to_def_id());
        if resolver.is_binding(root)
            || tcx
                .opt_parent(root)
                .is_some_and(|parent| resolver.is_pending_impl(parent))
        {
            continue;
        }
        // Of a `thread_local!`, only the initializer is the program's: the rest is the standard
        // library's storage of each thread's value.
        if matches!(
            resolver.thread_local_part(def),
            Some(ThreadLocalPart::Key { .. } | ThreadLocalPart::Expansion)
        ) {
            continue;
        }
        let scanned = scan_body(tcx, def);
        found.add(def, scanned.sites);
        let by = found.owner(def);
        if let (Owner::Item(item), Some((binding, span))) = (by, scanned.platform.first()) {
            platform.entry(item).or_insert_with(|| PlatformCall {
                binding: tcx.def_path_str(*binding),
                span: resolver.span(*span),
            });
        }
        // What a linked crate could not translate runs in the island, which compiles that crate
        // as it is, where the build has one: what calls it is set aside with it.
        let island_only = scanned
            .linked
            .iter()
            .filter_map(|item| resolver.symbol_of(*item))
            .find(|symbol| {
                resolver.is_linked_island_only(*symbol)
                    || (crossing.is_some() && resolver.is_linked_failure(*symbol))
            })
            .or_else(|| {
                scanned
                    .bounds
                    .iter()
                    .find_map(|(bound, ty)| through.island_only(*bound, *ty))
            });
        if let Some(symbol) = island_only {
            island_callers
                .entry(by)
                .or_insert_with(|| (symbol, resolver.span(tcx.def_span(def))));
        }
        for (bound, ty) in scanned.bounds {
            found.bound_trait.entry(bound).or_default().insert(by);
            found.bound.entry((bound, ty)).or_default().insert(by);
        }
        for built in scanned.built {
            if let Some(adt) = resolver.symbol_of(built.adt) {
                found.built.entry(adt).or_default().push((by, built));
            }
        }
        for symbol in scanned
            .named
            .into_iter()
            .filter_map(|item| resolver.symbol_of(item))
        {
            found.named.entry(symbol).or_default().insert(by);
        }
        for (symbol, span) in scanned
            .touched
            .into_iter()
            .filter_map(|(adt, span)| Some((resolver.symbol_of(adt)?, span)))
        {
            found
                .touched
                .entry(symbol)
                .or_default()
                .entry(by)
                .or_insert(span);
        }
        for symbol in scanned
            .mentioned
            .into_iter()
            .filter_map(|adt| resolver.symbol_of(adt))
        {
            found.mentioned.entry(symbol).or_default().insert(by);
        }
    }
    // A static that holds state is one value of the program, and what names it is kept.
    let stateful: BTreeMap<SymbolId, BTreeSet<Owner>> = resolver
        .symbol_ids
        .borrow()
        .iter()
        .filter(|(def, _)| def.as_local().is_some_and(|local| found.holds_state(local)))
        .map(|(_, symbol)| {
            (
                *symbol,
                found.named.get(symbol).cloned().unwrap_or_default(),
            )
        })
        .collect();
    // Each key of a `thread_local!` whose value has a destructor.
    let thread_local_drops: BTreeSet<SymbolId> = resolver
        .symbol_ids
        .borrow()
        .iter()
        .filter(|(def, _)| {
            def.as_local()
                .is_some_and(|local| found.drops_thread_local(local))
        })
        .map(|(_, symbol)| *symbol)
        .collect();
    // Every item that names one of those, which runs in the island once island code names it.
    let sharing: BTreeSet<SymbolId> = stateful
        .values()
        .flatten()
        .filter_map(|by| match by {
            Owner::Item(item) => Some(*item),
            Owner::Module(_) => None,
        })
        .collect();
    let shared = shared_files(tcx, modules);
    let implemented = implemented(resolver);
    // A type that has a need, and one whose destructor names a static that holds state: its
    // values stay in the island that holds the static, where the destructor runs.
    let mut needy: BTreeSet<Owner> = found
        .sites
        .keys()
        .copied()
        .chain(
            destroyed_types(resolver, &sharing)
                .into_iter()
                .map(Owner::Item),
        )
        .chain(seeded.iter().copied().map(Owner::Item))
        .collect();
    // For crates that link this one, a type they can name that holds a kept value is kept too,
    // so that they can lend it to their islands.
    let mut seeded = seeded.clone();
    if resolver.audience() == Audience::Crates {
        let kept: BTreeSet<SymbolId> = needy
            .iter()
            .filter_map(|owner| match owner {
                Owner::Item(symbol) => Some(*symbol),
                Owner::Module(_) => None,
            })
            .chain(dependency_kept(resolver))
            .collect();
        let holding = holding_types(resolver, &kept);
        needy.extend(holding.iter().copied().map(Owner::Item));
        seeded.extend(holding);
    }
    let handles = handle_types(resolver, &needy, &shared);
    let mut crosser = Crosser::new(resolver, &shared, &handles, crossing);
    let constructors = constructors(resolver, &mut crosser, &mut found);
    // What reaches the representation of a type whose values may stay in an island, and what
    // has a value of one.
    let representations: BTreeMap<SymbolId, BTreeMap<Owner, SpanId>> = found
        .touched
        .iter()
        .filter(|(adt, _)| handles.contains_key(adt))
        .map(|(adt, owners)| {
            let owners = owners
                .iter()
                .map(|(owner, span)| (*owner, resolver.span(*span)))
                .collect();
            (*adt, owners)
        })
        .collect();
    let mentions: BTreeMap<SymbolId, BTreeSet<Owner>> = found
        .mentioned
        .iter()
        .filter(|(adt, _)| handles.contains_key(adt))
        .map(|(adt, owners)| (*adt, owners.clone()))
        .collect();
    let enclosing: BTreeMap<SymbolId, SymbolId> = resolver
        .symbol_ids
        .borrow()
        .iter()
        .filter_map(|(def, symbol)| Some((*symbol, found.enclosing(def.as_local()?)?)))
        .collect();
    // Every item that has a need, reaches the representation of a type that has one, or names
    // a static that holds state, and every item one of those is written in.
    let mut concerned: Vec<SymbolId> = found
        .sites
        .keys()
        .chain(representations.values().flat_map(BTreeMap::keys))
        .filter_map(|owner| match owner {
            Owner::Item(symbol) => Some(*symbol),
            Owner::Module(_) => None,
        })
        .chain(forced.symbols.iter().copied())
        .chain(sharing.iter().copied())
        .chain(island_callers.keys().filter_map(|owner| match owner {
            Owner::Item(symbol) => Some(*symbol),
            Owner::Module(_) => None,
        }))
        .collect::<BTreeSet<SymbolId>>()
        .into_iter()
        .collect();
    let mut reach: BTreeMap<SymbolId, Reach> = resolver
        .symbol_ids
        .borrow()
        .iter()
        .filter_map(|(def, symbol)| {
            let named = found.named.remove(symbol).unwrap_or_default();
            Some((*symbol, found.reach(def.as_local()?, named)))
        })
        .collect();
    // What encloses each item set aside is set aside with it, and selection may set aside what
    // names one in turn, as the caller of a generic function that cannot be an island's: each
    // of those is a candidate too.
    let mut next = 0;
    while let Some(symbol) = concerned.get(next).copied() {
        // A cursor into a vector, below its length.
        next = next.saturating_add(1);
        let callers = match reach.get(&symbol) {
            Some(Reach::Named(owners) | Reach::Public(owners)) => owners
                .iter()
                .filter_map(|owner| match owner {
                    Owner::Item(caller) => Some(*caller),
                    Owner::Module(_) => None,
                })
                .collect(),
            Some(Reach::Everywhere) | None => Vec::new(),
        };
        for wider in enclosing.get(&symbol).copied().into_iter().chain(callers) {
            if !concerned.contains(&wider) {
                concerned.push(wider);
            }
        }
    }
    let mut candidates: BTreeMap<SymbolId, Result<Candidate, CannotCross>> = resolver
        .symbol_ids
        .borrow()
        .iter()
        .filter(|(_, symbol)| concerned.contains(symbol))
        .filter_map(|(def, symbol)| Some((*symbol, crosser.candidate(def.as_local()?))))
        .collect();
    // A generic function the program calls is an export at host proxies where nothing in the
    // island stands in its place, which selection decides.
    let generic: Vec<(SymbolId, LocalDefId)> = resolver
        .symbol_ids
        .borrow()
        .iter()
        .filter(|(_, symbol)| matches!(candidates.get(*symbol), Some(Err(CannotCross::Generic))))
        .filter_map(|(def, symbol)| Some((*symbol, def.as_local()?)))
        .collect();
    let proxied = generic
        .into_iter()
        .map(|(symbol, def)| (symbol, crosser.proxied(symbol, def)))
        .collect();
    let constructors = add_constructors(constructors, &mut candidates, &mut reach);
    let needs = found
        .sites
        .into_iter()
        .filter_map(|(owner, sites)| {
            let module = match owner {
                Owner::Item(symbol) => resolver.symbols.borrow().get(symbol)?.module,
                Owner::Module(module) => module,
            };
            Some(ItemNeeds {
                owner,
                module,
                sites: sites
                    .into_iter()
                    .map(|(need, span)| NeedSite {
                        need,
                        span: resolver.span(span),
                    })
                    .collect(),
            })
        })
        .collect();
    Classification {
        needs,
        enclosing,
        candidates,
        proxied,
        reach,
        stateful,
        thread_local_drops,
        records: crosser.records,
        payloads: crosser.payloads,
        trait_impls: trait_impls(&implemented, &handles),
        seeded,
        sealed: sealed_types(resolver),
        destructors: destructors(resolver, &handles),
        handles,
        representations,
        mentions,
        forced: forced.symbols,
        anchored: crossing::proxies::values::anchored(resolver),
        island_callers,
        constructors,
        foreign: foreign_imports(tcx),
        platform,
        island_values: crossing::proxies::values::island::island_module(resolver),
        renamed: crossing::proxies::values::visible::Visible::of(tcx).renaming(),
        layouts: layout_facts(tcx)
            .into_iter()
            .map(|(fact, _)| fact)
            .collect(),
        session: Session {
            crate_name: tcx.crate_name(LOCAL_CRATE).to_string(),
            unit: if tcx.entry_fn(()).is_some() {
                Unit::Binary
            } else {
                Unit::Library
            },
            root: root_file(tcx),
            pointer_width: u32::try_from(tcx.data_layout.pointer_size().bits()).unwrap_or(u32::MAX),
            atomic_width: tcx.sess.target.max_atomic_width(),
            table_group: crate::resolve::target::table_group(tcx),
            overflow_checks: tcx.sess.overflow_checks(),
            debug_assertions: tcx.sess.opts.debug_assertions,
            panics: resolver.program().panics,
            hosts: resolver.hosting(),
            audience: resolver.audience(),
        },
    }
}
