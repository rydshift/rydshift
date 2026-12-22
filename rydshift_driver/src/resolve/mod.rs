//! The resolve stage: rustc's analysis of a crate becomes the Rydshift IR. This is the only
//! code that reads rustc; everything it learns that a back end needs goes into the IR.

mod associated_bounds;
mod body;
mod caches;
mod calls;
pub mod classify;
mod clauses;
mod closures;
pub mod constructors;
mod crossing;
mod crossing_closures;
pub mod declared;
pub mod deferred;
mod evaluated;
mod expr;
mod for_loops;
pub mod format;
mod generics;
pub(crate) mod host;
mod island_payloads;
mod island_proofs;
mod items;
mod layouts;
mod lending;
mod literals;
mod mono;
pub(crate) mod numbering;
mod owners;
mod paths;
mod provided;
mod reexports;
mod reporting;
pub mod resolution;
mod selection;
pub mod spans;
mod std_locations;
mod target;
mod thread_local;
mod tracking;
mod translation;
mod types;

use std::cell::{Cell, OnceCell, Ref, RefCell};
use std::collections::{BTreeMap, BTreeSet};
use std::rc::Rc;

use deferred::{Deferred, Errors};
use layouts::{LayoutDemands, LayoutNeed, Template};
use rustc_data_structures::fx::{FxHashMap, FxHashSet};
use rustc_hir::def_id::{DefId, LOCAL_CRATE, LocalDefId};
use rustc_middle::ty::{Ty, TyCtxt};
use rustc_span::{ErrorGuaranteed, Span};
use rydshift_ir::adt::Opaque;
use rydshift_ir::call::TypeIdentity;
use rydshift_ir::crossing::{IntegerSites, StdCallee};
use rydshift_ir::island::classification::{Audience, Hosting};
use rydshift_ir::island::select::Export;
use rydshift_ir::island::shim::values::Families;
use rydshift_ir::layout::IdentityEntry;
use rydshift_ir::link::{Failure, ItemKey, ItemPath, PortableTemplate};
use rydshift_ir::need::Need;
use rydshift_ir::pattern::AlternativesId;
use rydshift_ir::symbol::{CrateKey, ModuleId, PanicLocation, SpanId, SymbolId, SymbolTable};
use rydshift_ir::translation::{Settings, Translation};
use rydshift_ir::{Linked, Origin};
use spans::SpanTable;
use types::projected::Contents;

pub struct Resolver<'tcx> {
    pub tcx: TyCtxt<'tcx>,
    /// The items that are not translated; none of them is resolved.
    set_aside: BTreeSet<SymbolId>,
    /// The items set aside that are reached through an export of an island.
    islands: BTreeMap<SymbolId, Export>,
    constructors: RefCell<constructors::Constructors>,
    /// The types set aside whose values stay in the island, and the exports that drop and copy
    /// one.
    opaque: BTreeMap<SymbolId, Opaque>,
    spans: RefCell<SpanTable>,
    symbols: RefCell<SymbolTable>,
    symbol_ids: RefCell<FxHashMap<DefId, SymbolId>>,
    /// The item each symbol of the crate names: `symbol_ids` the other way.
    def_ids: RefCell<FxHashMap<SymbolId, DefId>>,
    /// The items of the crates the crate links, by their keys.
    linked: FxHashMap<ItemKey, SymbolId>,
    /// The crates the crate links, as each resolved itself.
    linked_crates: Vec<Linked>,
    module_ids: FxHashMap<LocalDefId, ModuleId>,
    /// The module being resolved, which an error is charged to.
    current: Cell<Option<ModuleId>>,
    /// The item whose types are being resolved: its bounds hold, and the parameters they name
    /// are of its generics.
    owner: Cell<Option<DefId>>,
    /// The item being resolved, which what cannot be translated is charged to: `owner`, apart
    /// from another item's declaration resolved for it.
    charged: Cell<Option<DefId>>,
    /// An item whose own parameters the types being resolved name past every parameter of
    /// `owner`'s generics, each moved there (`owners.rs`: `following`).
    following: Cell<Option<DefId>>,
    /// Modules with something the IR cannot express; they are left out of the crate.
    failed_modules: RefCell<BTreeSet<ModuleId>>,
    failure: Cell<Option<ErrorGuaranteed>>,
    /// The or-patterns resolved so far, which names the next one.
    alternatives: Cell<usize>,
    /// Whether what cannot be translated is reported, or kept with its item.
    errors: Errors,
    deferred: RefCell<Deferred>,
    /// The items of linked crates that cannot be translated, by the index of their failure.
    linked_failures: BTreeMap<SymbolId, usize>,
    linked_failure_list: Vec<Failure>,
    /// The generic functions of linked crates that only an island runs.
    linked_island_only: BTreeSet<SymbolId>,
    /// The generic island functions of linked crates reached through an export for each instance
    /// their crate makes, with those.
    linked_instances: BTreeMap<SymbolId, BTreeSet<TypeIdentity>>,
    /// The crate's own items that classification found only an island runs.
    island_run: RefCell<BTreeSet<SymbolId>>,
    /// The linked crates whose island code runs threads.
    linked_threads: BTreeSet<CrateKey>,
    /// Whether the crate's code, or a linked crate's, makes a raw pointer or writes one with
    /// `{:p}`: where a borrow of a part of a generic place records where it lies.
    makes_addresses: Cell<bool>,
    /// The crates each linked crate links.
    linked_links: BTreeMap<CrateKey, BTreeSet<CrateKey>>,
    /// The items the published translation of the crate does not have.
    absent: BTreeSet<ItemPath>,
    /// What each site of the crate demands the layouts of (`layouts/`).
    layout_demands: RefCell<LayoutDemands<'tcx>>,
    /// Where the standard library calls the tracked closures generic code hands it.
    relayed: OnceCell<calls::relayed::Relayed>,
    /// The proofs made so far in the crate, each by what it is made of: a bound proved at many
    /// places is one proof, which the IR holds and writes once (`body/proofs/store.rs`).
    proved: RefCell<body::proofs::store::Proved<'tcx>>,
    /// The proof a demand being settled was made in, whose failures fail every item that reaches
    /// that proof (`layouts/`).
    settling: Cell<Option<usize>>,
    /// How many failures have been reported so far: a proof whose making reported one is made
    /// again where it is next asked for, so that the failure is reported there too.
    reported: Cell<usize>,
    /// Those rebuilt here, or what of them cannot be.
    rebuilt_needs: RefCell<FxHashMap<DefId, Result<Vec<LayoutNeed<'tcx>>, String>>>,
    /// Those rebuilt here, or what of them cannot be.
    rebuilt_requirements: RefCell<FxHashMap<DefId, Result<Vec<LayoutNeed<'tcx>>, String>>>,
    /// The composed types of the crate's items' generics whose identities generic code reads
    /// (`layouts/identities.rs`).
    identity_templates: RefCell<Vec<Template<'tcx>>>,
    /// The same of the linked crates' items, as their crates wrote them.
    linked_templates: Vec<PortableTemplate>,
    /// rustc's identity of each instance of a composed type the linked crates' code
    /// instantiates.
    linked_identities: Vec<IdentityEntry>,
    /// The platforms whose bindings the back end reaches and the needs it expresses, which
    /// selection says.
    reach: host::Reach,
    /// What a platform's attribute says of each item read so far.
    host_items: RefCell<FxHashMap<DefId, Option<host::HostItem>>>,
    /// What `[translation]` decides of the crate.
    translation: Translation,
    /// What the settings name that the crate does not have, where another crate of its package has
    /// its name and may have it.
    unnamed: Option<Rc<RefCell<Vec<String>>>>,
    /// The island values the crate is analysed with and those its classification finds
    /// (`classify/crossing/proxies/values.rs`).
    island_values: RefCell<classify::crossing::proxies::values::IslandValues<'tcx>>,
    /// What `#[rydshift_tool::translate(..)]` sets on each item read so far.
    attribute_settings: RefCell<FxHashMap<LocalDefId, Settings>>,
    /// Where each standard function called so far has integers of its own that the program
    /// holds otherwise than the runtime.
    integer_sites: RefCell<FxHashMap<StdCallee, IntegerSites>>,
    /// The constants and statics valued by what rustc evaluated, whose initializers need more.
    evaluated: RefCell<FxHashMap<LocalDefId, evaluated::Evaluated<'tcx>>>,
    /// The constants generic code computes that the module being resolved names.
    pub(crate) computed: RefCell<Vec<rydshift_ir::ComputedConst>>,
    /// The projections each type's fields name (`types/projected.rs`).
    adt_projections: RefCell<FxHashMap<DefId, Rc<[Ty<'tcx>]>>>,
    /// The projections met while a type's fields are searched for theirs.
    recorded_projections: RefCell<Option<Vec<Ty<'tcx>>>>,
    /// What conforms to a protocol of the platform's that each type's fields name, of types of its
    /// parameters, by the trait that stands for it (`types/projected.rs`).
    adt_contents: RefCell<FxHashMap<DefId, Contents<'tcx>>>,
    /// Those met while a type's fields are searched for theirs.
    recorded_contents: RefCell<Vec<(DefId, Ty<'tcx>)>>,
    /// Whether what cannot be translated goes unreported, while a type's fields are searched
    /// for their projections: resolving the type reports it.
    quiet: Cell<bool>,
    /// Whether a projection of a known type is kept as written, as the side of a bound's
    /// equality that names what the equality pins.
    pinning: Cell<bool>,
    /// The closures of the crate a worker's message may hold (`host/web/messages.rs`).
    crossing_closures: RefCell<FxHashSet<LocalDefId>>,
    /// Where each closure resolved so far is written.
    closure_spans: RefCell<FxHashMap<LocalDefId, SpanId>>,
    /// The generic functions that make a function, a constructor or a trait's method a value,
    /// which a worker's message may hold as a function pointer.
    valued_owners: RefCell<FxHashSet<LocalDefId>>,
    /// Where each function value of generic code that names none of its parameters is made.
    plain_values: RefCell<FxHashSet<SpanId>>,
    /// Whether a worker's message was walked, which only a crate that spawns workers does.
    messages_walked: Cell<bool>,
    /// The closures of linked crates a worker's message may hold, each with a body of the
    /// crate's that found it, whose context its instances are resolved in.
    linked_crossing: RefCell<Vec<(DefId, LocalDefId)>>,
    /// A body that walked a worker's message, whose context what the crate registers for linked
    /// crates' generic functions is resolved in.
    messages_owner: Cell<Option<LocalDefId>>,
    /// Where each item's bodies are written out once it is resolved, where the build keeps the
    /// crate's IR, and what is kept of them (`held::HeldItems`).
    bodies: RefCell<Option<rydshift_ir::link::BodyWriter>>,
    held: RefCell<rydshift_ir::held::HeldItems>,
    /// What the collections that cross to the crate's island keep (`island_proofs.rs`).
    island_proofs: RefCell<island_proofs::IslandProofs<'tcx>>,
    /// The coroutines whose types are being resolved (`types/coroutine.rs`).
    coroutines: types::coroutine::Coroutines<'tcx>,
    /// Per-session and per-resolver memoization caches (`caches.rs`).
    pub(in crate::resolve) caches: caches::ResolverCaches<'tcx>,
}

impl<'tcx> Resolver<'tcx> {
    /// The id of an or-pattern, which no other of the crate has.
    pub fn alternatives_id(&self) -> AlternativesId {
        let id = self.alternatives.get();
        self.alternatives.set(id.saturating_add(1));
        AlternativesId(id)
    }

    /// The resolver with `set_aside` as the items it does not resolve, of which `islands`
    /// are reached through an export and `opaque` are types whose values stay in the island.
    pub fn setting_aside(
        mut self,
        set_aside: BTreeSet<SymbolId>,
        islands: BTreeMap<SymbolId, Export>,
        opaque: BTreeMap<SymbolId, Opaque>,
    ) -> Self {
        self.set_aside = set_aside;
        self.islands = islands;
        self.opaque = opaque;
        self.caches.island_only_impls.get_mut().clear();
        self
    }

    /// The resolver, told which platforms the back end reaches and which needs it expresses.
    pub fn reaching(mut self, reach: host::Reach) -> Self {
        self.reach = reach;
        self
    }

    /// Whether the back end's language expresses `need`, so that what has it is resolved.
    pub(in crate::resolve) fn expresses(&self, need: Need) -> bool {
        self.reach.expresses.contains(&need)
    }

    /// When `def_id` is a type whose values stay in the island: the exports that drop and copy
    /// one, if the island gives any.
    pub fn opaque(&self, def_id: DefId) -> Option<&Opaque> {
        self.opaque.get(&self.symbol_of(def_id)?)
    }

    /// The export `def_id` is reached through, when it is an island.
    pub fn island(&self, def_id: DefId) -> Option<&Export> {
        self.islands.get(&self.symbol_of(def_id)?)
    }

    /// Names `def_id` by `symbol`, both ways.
    fn name_symbol(&self, def_id: DefId, symbol: SymbolId) {
        self.symbol_ids.borrow_mut().insert(def_id, symbol);
        self.def_ids.borrow_mut().insert(symbol, def_id);
    }

    /// The items named so far.
    pub fn symbol_table(&self) -> Ref<'_, SymbolTable> {
        self.symbols.borrow()
    }

    /// Whether a linked crate has a function that only an island runs.
    pub fn links_island_only(&self) -> bool {
        !self.linked_island_only.is_empty()
    }

    /// Whether `symbol` is a linked crate's function that only an island runs.
    pub fn is_linked_island_only(&self, symbol: SymbolId) -> bool {
        self.linked_island_only.contains(&symbol)
    }

    /// Whether the crate's code, or a linked crate's, makes a raw pointer or writes one with
    /// `{:p}`.
    pub fn makes_addresses(&self) -> bool {
        self.makes_addresses.get()
    }

    /// Notes that the crate's own code makes a raw pointer or writes one with `{:p}`.
    pub fn note_pointers(&self, made: bool) {
        self.makes_addresses.set(self.makes_addresses.get() || made);
    }

    /// Whether the island code of the linked crate `krate` runs threads.
    pub fn runs_threads_in_island(&self, krate: CrateKey) -> bool {
        self.linked_threads.contains(&krate)
    }

    /// Whether the linked crate `krate` links `other`, and so can name its types.
    pub fn links_to(&self, krate: CrateKey, other: CrateKey) -> bool {
        self.linked_links
            .get(&krate)
            .is_some_and(|links| links.contains(&other))
    }

    /// Whether `def_id` is an item that is not translated.
    pub fn is_set_aside(&self, def_id: DefId) -> bool {
        self.symbol_of(def_id)
            .is_some_and(|symbol| self.set_aside.contains(&symbol))
    }

    pub fn span(&self, span: Span) -> SpanId {
        self.spans.borrow_mut().add(span)
    }

    pub(crate) fn span_count(&self) -> usize {
        self.spans.borrow().len()
    }

    pub(crate) fn truncate_spans(&self, len: usize) {
        self.spans.borrow_mut().truncate(len);
    }

    pub(in crate::resolve) fn caller_location(&self, span: Span) -> PanicLocation {
        self.spans.borrow_mut().caller_location(self.tcx, span)
    }

    /// The item `def_id` is: one of the crate's, or one of a crate it links.
    pub fn symbol_of(&self, def_id: DefId) -> Option<SymbolId> {
        let own = self.symbol_ids.borrow().get(&def_id).copied();
        own.or_else(|| self.linked_symbol(def_id))
    }

    /// Whether `def_id` is a type of a crate the crate links whose values stay in that crate's
    /// island.
    fn linked_opaque(&self, def_id: DefId) -> bool {
        let Some(symbol) = self.linked_symbol(def_id) else {
            return false;
        };
        self.caches
            .linked_by_key
            .get(&symbol.krate)
            .and_then(|index| self.linked_crates.get(*index))
            .is_some_and(|linked| linked.opaque.contains(&symbol))
    }

    /// What the crates that call `symbol`, an item of a linked crate, read of it beside the
    /// item, as its crate wrote it (`link::Extras`).
    pub(in crate::resolve) fn linked_extras(
        &self,
        symbol: SymbolId,
    ) -> Result<Option<std::rc::Rc<rydshift_ir::link::Extras>>, String> {
        self.caches
            .linked_by_key
            .get(&symbol.krate)
            .and_then(|index| self.linked_crates.get(*index))
            .map_or(Ok(None), |linked| linked.items.extras(symbol))
    }

    /// Whether the values of `def_id`, a type of the crate's or of one it links, stay in an
    /// island, held here by handles.
    pub fn stays_in_island(&self, def_id: DefId) -> bool {
        self.opaque(def_id).is_some() || self.linked_opaque(def_id)
    }

    fn linked_symbol(&self, def_id: DefId) -> Option<SymbolId> {
        if def_id.is_local() || self.linked.is_empty() {
            return None;
        }
        if let Some(cached) = self.caches.linked_symbols.borrow().get(&def_id).copied() {
            return cached;
        }
        let symbol = self.linked.get(&item_key(self.tcx, def_id)).copied();
        self.caches
            .linked_symbols
            .borrow_mut()
            .insert(def_id, symbol);
        symbol
    }

    /// Reports `def_id` at `span` when it is a type of a crate the crate links whose values
    /// stay in that crate's island: only code set aside there reads, builds or matches its
    /// fields. Whether it was reported.
    pub fn reject_linked_fields(&self, def_id: DefId, span: Span) -> bool {
        let opaque = self.linked_opaque(def_id);
        if opaque {
            self.error(
                span,
                format!(
                    "rydshift: the values of `{}` stay in the island of the library that declares it, and only code set aside there reads, builds or matches its fields",
                    self.tcx.def_path_str(def_id)
                ),
            );
        }
        opaque
    }

    /// What names the crate's public items: the program, or only the crates that link it.
    pub fn audience(&self) -> Audience {
        match self.errors {
            Errors::Reported => Audience::Program,
            Errors::Deferred => Audience::Crates,
        }
    }

    /// Whether a dependency the crate links has island functions.
    pub fn hosting(&self) -> Hosting {
        let hosts = self
            .linked_crates
            .iter()
            .filter(|linked| !matches!(linked.origin, Origin::Package { .. }))
            .any(|linked| !linked.island_symbols.is_empty());
        if hosts {
            Hosting::Dependencies
        } else {
            Hosting::Itself
        }
    }

    /// Whether `def_id` is code that is translated, here or with a crate the crate links,
    /// rather than the standard library's.
    pub fn is_user(&self, def_id: DefId) -> bool {
        def_id.is_local() || self.linked_symbol(def_id).is_some()
    }

    fn module_of(&self, module: LocalDefId) -> Option<ModuleId> {
        self.module_ids.get(&module).copied()
    }
}

/// The path of `def_id` that every build of its crate gives it.
/// The stack left below which resolving what nests first grows the stack, and by how much: code a
/// macro writes, and the types combinators build, nest far deeper than the compiler thread's stack
/// holds, as rustc's own passes allow.
const RED_ZONE: usize = 100 * 1024;
const GROWN_BY: usize = 1024 * 1024;

/// Runs `enter`, which resolves a nested expression or type, on a stack grown where it runs low.
pub(in crate::resolve) fn nested<R>(enter: impl FnOnce() -> R) -> R {
    stacker::maybe_grow(RED_ZONE, GROWN_BY, enter)
}

pub(in crate::resolve) fn item_path(tcx: TyCtxt<'_>, def_id: DefId) -> ItemPath {
    ItemPath(tcx.def_path(def_id).to_string_no_crate_verbose())
}

/// The key of `def_id` that every session reading its crate gives it.
fn item_key(tcx: TyCtxt<'_>, def_id: DefId) -> ItemKey {
    let (first, second) = tcx.def_path_hash(def_id).0.split();
    ItemKey(first.as_u64(), second.as_u64())
}

/// The key of the crate rustc is analysing.
pub fn local_crate_key(tcx: TyCtxt<'_>) -> CrateKey {
    CrateKey(tcx.stable_crate_id(LOCAL_CRATE).as_u64())
}

impl Resolver<'_> {
    /// The crate is analysed with `injected`, the code of island values.
    pub fn analysed_with(&self, injected: Families) {
        let mut values = self.island_values.borrow_mut();
        values.injected = injected.code.into_keys().collect();
        values.injected_features = injected.features;
        values.adapting.analysed = injected.adapters;
    }

    /// Each item's bodies are written out with `bodies` once it is resolved.
    pub fn writing_bodies(&self, bodies: rydshift_ir::link::BodyWriter) {
        self.bodies.replace(Some(bodies));
    }

    /// Writes out the bodies of `item`, resolved, where the crate's are written out, and keeps
    /// what the passes after resolution read of them.
    pub(in crate::resolve) fn hold(&self, item: &mut rydshift_ir::item::Item) {
        let mut bodies = self.bodies.borrow_mut();
        let Some(writer) = bodies.as_mut() else {
            return;
        };
        let held = self
            .held
            .borrow_mut()
            .hold(item, &mut |body| writer.write(body));
        if let Err(message) = held {
            self.error_unplaced(format!(
                "rydshift: cannot write out the bodies of the crate: {message}"
            ));
        }
    }

    /// Whether the crate enables the unstable feature `feature` itself, not for the code of
    /// island values the driver writes into it.
    pub(in crate::resolve) fn enables(&self, feature: rustc_span::Symbol) -> bool {
        self.tcx.features().enabled(feature)
            && !self
                .island_values
                .borrow()
                .injected_features
                .contains(feature.as_str())
    }

    /// Whether the crate was analysed with the program's code of every family of island values a
    /// generic function among `exported` found, and with what its adapters stand on.
    pub fn settled_island_values(&self, exported: &BTreeSet<SymbolId>) -> bool {
        self.island_values.borrow().settled(exported)
    }

    /// What the crate is analysed again with.
    pub fn analysed_next(&self, exported: &BTreeSet<SymbolId>) -> Families {
        self.island_values.borrow().analysed_next(self, exported)
    }
}
