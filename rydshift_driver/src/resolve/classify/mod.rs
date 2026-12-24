//! Classification: before any body is resolved, what each item does that an output language
//! may have no exact form for. A need is read off rustc's own types and THIR, so an item
//! that has one never has to be resolved to find it.

mod bounds;
mod built;
pub(in crate::resolve) mod crossing;
mod forced;
mod foreign;
mod found;
mod handles;
pub(in crate::resolve) mod home;
mod implied;
mod island_run;
pub(crate) mod layout;
mod linked_place;
mod placement;
pub(in crate::resolve) mod scan;
mod scanned;
mod statics;
mod through;
mod trampolines;
mod type_needs;
pub(in crate::resolve) mod wrapping;

use std::collections::{BTreeMap, BTreeSet};

use rustc_hir::def_id::{LOCAL_CRATE, LocalDefId};
use rydshift_ir::Origin;
use rydshift_ir::backend::Capabilities;
use rydshift_ir::island::classification::{Owner, PlatformCall, Session};
use rydshift_ir::island::manifest::{LayoutFact, Unit};
use rydshift_ir::island::path::Forced;
use rydshift_ir::symbol::SymbolId;

use super::Resolver;
use super::items::free_items;
use super::thread_local::ThreadLocalPart;
use bounds::Required;
use forced::forced_items;
use foreign::foreign_imports;
use found::Found;
use handles::{destroyed_types, implemented, sealed_types};
use home::place::{place, root_file, shared_files};
use layout::layout_facts;
use scan::scan_body;
pub use scanned::ScannedCrate;
use scanned::{FoundData, IslandScan};
use through::Through;
use trampolines::trampoline_counts;

/// Scans the crate's declarations and THIR bodies once for classification. Symbols must already
/// be declared. `capabilities` say what the back end expresses, and what of the build's islands
/// decides what crosses to them. Call `ScannedCrate::finalize` to build a `Classification` for a
/// given `seeded` set.
pub fn scan_crate<'tcx>(
    resolver: &Resolver<'tcx>,
    modules: &[LocalDefId],
    forced: &Forced,
    capabilities: &Capabilities,
    origin: &Origin,
) -> ScannedCrate<'tcx> {
    let crossing = capabilities.islands.crossing();
    let tcx = resolver.tcx;
    let forced = forced_items(resolver, forced);
    for error in &forced.errors {
        resolver.error_unplaced(error);
    }
    for path in &forced.unnamed {
        resolver.error_unnamed(path.clone());
    }
    let mut found = Found {
        resolver,
        sites: BTreeMap::new(),
        named: BTreeMap::new(),
        touched: BTreeMap::new(),
        mentioned: BTreeMap::new(),
        addressed: BTreeSet::new(),
        reads_addresses: BTreeSet::new(),
        gives_lent: BTreeSet::new(),
        required: Required::default(),
        built: BTreeMap::new(),
    };
    for module in modules {
        for def in free_items(resolver, *module) {
            found.declaration(def);
        }
    }
    let mut platform = BTreeMap::new();
    let mut island_callers = BTreeMap::new();
    let mut linked_threads = false;
    let mut makes_pointers = false;
    // The functions that hand what they call of the program's a run they are lent.
    let mut handing = BTreeSet::new();
    let mut through = Through::new(resolver);
    let mut reified = Vec::new();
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
        let need_island_details = crossing.is_some();
        let need_bounds = need_island_details || resolver.links_island_only();
        let mut scanned = scan_body(resolver, def, need_bounds, need_island_details);
        makes_pointers = makes_pointers || scanned.makes_pointer;
        reified.extend(scanned.reified.drain(..).map(|ty| (def, ty)));
        // What a linked crate could not translate runs in the island, which compiles that crate
        // as it is, where the build has one: what calls it is set aside with it, and runs the
        // threads that crate's island code runs.
        let mut island_only: Vec<SymbolId> = scanned
            .linked
            .iter()
            .filter_map(|item| resolver.symbol_of(*item))
            .filter(|symbol| {
                resolver.is_linked_island_only(*symbol)
                    || (crossing.is_some() && resolver.is_linked_failure(*symbol))
            })
            .chain(
                scanned
                    .bounds
                    .iter()
                    .filter_map(|bound| through.island_only(*bound)),
            )
            .collect();
        // An initializer rustc evaluates runs as the crate is compiled, so what it needs is no
        // need of the program's where its value is one an expression makes.
        if (!scanned.sites.is_empty() || !scanned.platform.is_empty() || !island_only.is_empty())
            && resolver.valued_by_evaluation(def)
        {
            scanned.sites.clear();
            scanned.platform.clear();
            scanned.linked.clear();
            scanned.bounds.clear();
            island_only.clear();
        }
        found.add(def, scanned.sites);
        let by = found.owner(def);
        if scanned.reads_address {
            found.reads_addresses.insert(by);
        }
        if let Owner::Item(symbol) = by {
            match scan::gives_lent_run(tcx, def) {
                scan::LentRun::Given => {
                    found.gives_lent.insert(symbol);
                }
                scan::LentRun::Handed => {
                    handing.insert(symbol);
                }
                scan::LentRun::Kept => {}
            }
        }
        if let (Owner::Item(item), Some((binding, span))) = (by, scanned.platform.first()) {
            platform.entry(item).or_insert_with(|| PlatformCall {
                binding: tcx.def_path_str(*binding),
                span: resolver.span(*span),
            });
        }
        linked_threads = linked_threads
            || island_only
                .iter()
                .any(|symbol| resolver.runs_threads_in_island(symbol.krate));
        if let Some(symbol) = island_only.first().copied() {
            island_callers
                .entry(by)
                .or_insert_with(|| (symbol, resolver.span(tcx.def_span(def))));
        }
        for bound in scanned.bounds {
            found.required.add(tcx, bound, by);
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
        found.addressed.extend(
            scanned
                .addressed
                .into_iter()
                .filter_map(|adt| resolver.symbol_of(adt)),
        );
    }
    // What makes an instance of a linked crate's island function that crate has no export of makes
    // it in this crate's island, which compiles that crate as it is.
    for (function, made) in resolver.unlisted_instances() {
        for maker in made.makers.iter().filter_map(|maker| maker.as_local()) {
            linked_threads = linked_threads || resolver.runs_threads_in_island(function.krate);
            island_callers
                .entry(found.owner(maker))
                .or_insert_with(|| (function, resolver.span(tcx.def_span(maker))));
        }
    }
    // Where the program reads no address, where what it calls is handed lies is never read.
    if makes_pointers || resolver.makes_addresses() {
        found.gives_lent.extend(handing);
    }
    let enclosing: BTreeMap<SymbolId, SymbolId> = resolver
        .symbol_ids
        .borrow()
        .iter()
        .filter_map(|(def, symbol)| Some((*symbol, found.enclosing(def.as_local()?)?)))
        .collect();
    let session = Session {
        crate_name: tcx.crate_name(LOCAL_CRATE).to_string(),
        identity: origin.identity(tcx.crate_name(LOCAL_CRATE).as_str()),
        unit: if tcx.entry_fn(()).is_some() {
            Unit::Binary
        } else {
            Unit::Library
        },
        root: root_file(tcx),
        pointer_width: u32::try_from(tcx.data_layout.pointer_size().bits()).unwrap_or(u32::MAX),
        atomic_width: tcx.sess.target.max_atomic_width(),
        table_group: crate::resolve::target::table_group(tcx),
        numbering: crate::resolve::numbering::numbering(tcx).unwrap_or_else(|message| {
            // The build stops at the error; the session is not compiled with this numbering.
            tcx.dcx().err(message);
            rydshift_ir::island::numbering::Numbering::default()
        }),
        overflow_checks: tcx.sess.overflow_checks(),
        debug_assertions: tcx.sess.opts.debug_assertions,
        panics: resolver.program().panics,
        hosts: resolver.hosting(),
        audience: resolver.audience(),
    };
    let island = crossing.map(|crossing| {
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
        resolver.adapters_found(&|module| place(tcx, module, &shared));
        let implemented = implemented(resolver);
        let destroyed = destroyed_types(resolver, &sharing);
        IslandScan {
            crossing,
            stateful,
            thread_local_drops,
            sharing,
            shared,
            implemented,
            destroyed,
            sealed: sealed_types(resolver),
            foreign: foreign_imports(resolver),
            platform,
            renamed: crossing::proxies::values::visible::Visible::of(tcx).renaming(),
            trampolines: trampoline_counts(resolver, &reified),
            layouts: layout_facts(tcx)
                .into_iter()
                .map(|(fact, span)| LayoutFact {
                    column: resolver.column_on_disk(span.lo()).saturating_add(1),
                    ..fact
                })
                .collect(),
        }
    });
    ScannedCrate {
        found: FoundData {
            sites: found.sites,
            named: found.named,
            touched: found.touched,
            mentioned: found.mentioned,
            addressed: found.addressed,
            reads_addresses: found.reads_addresses,
            gives_lent: found.gives_lent,
            required: found.required,
            built: found.built,
        },
        enclosing,
        forced: forced.symbols,
        island_callers,
        linked_threads,
        makes_pointers,
        session,
        expresses: capabilities.expresses.clone(),
        island,
    }
}
