//! The resolve stage: rustc's analysis of a crate becomes the Rydshift IR. This is the only
//! code that reads rustc; everything it learns that a back end needs goes into the IR.

mod body;
mod calls;
pub mod classify;
mod clauses;
mod closures;
pub mod constructors;
mod crossing;
mod crossing_closures;
pub mod deferred;
mod expr;
mod for_loops;
pub mod format;
mod generics;
pub(crate) mod host;
mod items;
mod layouts;
mod lending;
mod literals;
mod mono;
mod owners;
mod paths;
mod provided;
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

use std::cell::{Cell, Ref, RefCell};
use std::collections::{BTreeMap, BTreeSet};
use std::rc::Rc;

use deferred::{Deferred, Errors};
use layouts::{LayoutDemands, LayoutNeed, Template};
use rustc_data_structures::fx::{FxHashMap, FxHashSet};
use rustc_hir::def::DefKind;
use rustc_hir::def_id::{CRATE_DEF_ID, DefId, LOCAL_CRATE, LocalDefId};
use rustc_middle::ty::{Ty, TyCtxt};
use rustc_span::{ErrorGuaranteed, Span};
use rydshift_ir::adt::{Opaque, Representation};
use rydshift_ir::crossing::{IntegerSites, StdCallee};
use rydshift_ir::island::classification::{Audience, Hosting};
use rydshift_ir::island::home::has_island_functions;
use rydshift_ir::island::select::Export;
use rydshift_ir::item::Item;
use rydshift_ir::layout::IdentityEntry;
use rydshift_ir::link::{
    Failure, ItemKey, ItemPath, Library, PortableNeed, PortableTemplate, PortableType,
};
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
    /// The items the published translation of the crate does not have.
    absent: BTreeSet<ItemPath>,
    /// What each site of the crate demands the layouts of (`layouts/`).
    layout_demands: RefCell<LayoutDemands<'tcx>>,
    /// The types each function and impl of a linked crate needs the layouts of, as its crate
    /// wrote them.
    linked_needs: FxHashMap<SymbolId, Vec<PortableNeed>>,
    /// Those rebuilt here, or what of them cannot be.
    rebuilt_needs: RefCell<FxHashMap<DefId, Result<Vec<LayoutNeed<'tcx>>, String>>>,
    /// The types each call of a linked crate's trait method hands the layouts of, as its crate
    /// wrote them.
    linked_requirements: FxHashMap<SymbolId, Vec<PortableNeed>>,
    /// Those rebuilt here, or what of them cannot be.
    rebuilt_requirements: RefCell<FxHashMap<DefId, Result<Vec<LayoutNeed<'tcx>>, String>>>,
    /// The types each function of a linked crate is handed the message codecs of, as its
    /// crate wrote them (`layouts/codecs.rs`).
    linked_codec_needs: FxHashMap<SymbolId, Vec<PortableType>>,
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
    /// What `#[rydshift_tool::translate(..)]` sets on each item read so far.
    attribute_settings: RefCell<FxHashMap<LocalDefId, Settings>>,
    /// Where each standard function called so far has integers of its own that the program
    /// holds otherwise than the runtime.
    integer_sites: RefCell<FxHashMap<StdCallee, IntegerSites>>,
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
    /// Whether the proofs being made are what a collection is built with, whose keys Rust hashes
    /// and orders only where a method bound by that is called.
    constructing: Cell<bool>,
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

    /// Whether `def_id` is an item that is not translated.
    pub fn is_set_aside(&self, def_id: DefId) -> bool {
        self.symbol_of(def_id)
            .is_some_and(|symbol| self.set_aside.contains(&symbol))
    }

    pub fn span(&self, span: Span) -> SpanId {
        self.spans.borrow_mut().add(span)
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
        self.linked_crates
            .iter()
            .flat_map(|linked| &linked.modules)
            .flat_map(|module| &module.items)
            .any(|item| {
                matches!(item, Item::Adt(adt)
                    if adt.symbol == symbol
                        && matches!(adt.representation, Representation::Opaque(_)))
            })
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
        self.linked.get(&item_key(self.tcx, def_id)).copied()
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
            .filter(|linked| matches!(linked.origin, Origin::Dependency { .. }))
            .any(|linked| {
                has_island_functions(linked.modules.iter().flat_map(|module| &module.items))
            });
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
pub(in crate::resolve) fn item_path(tcx: TyCtxt<'_>, def_id: DefId) -> ItemPath {
    ItemPath(tcx.def_path(def_id).to_string_no_crate_verbose())
}

/// The key of `def_id` that every session reading its crate gives it.
fn item_key(tcx: TyCtxt<'_>, def_id: DefId) -> ItemKey {
    let (first, second) = tcx.def_path_hash(def_id).0.split();
    ItemKey(first.as_u64(), second.as_u64())
}

/// The path of a module from the crate root.
fn module_path(tcx: TyCtxt<'_>, module: LocalDefId) -> Vec<String> {
    tcx.def_path(module.to_def_id())
        .data
        .iter()
        .map(|component| component.data.to_string())
        .collect()
}

/// The key of the crate rustc is analysing.
pub fn local_crate_key(tcx: TyCtxt<'_>) -> CrateKey {
    CrateKey(tcx.stable_crate_id(LOCAL_CRATE).as_u64())
}

/// Names the modules and items of the crate rustc has analysed, in the order the modules are
/// resolved in. Nothing is resolved yet. The items of `linked` keep the ids they were given.
pub fn declare_crate(
    tcx: TyCtxt<'_>,
    linked: Vec<Library>,
    errors: Errors,
    absent: BTreeSet<ItemPath>,
    translation: Translation,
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
    let mut linked_failures = BTreeMap::new();
    let mut linked_failure_list = Vec::new();
    let mut linked_island_only = BTreeSet::new();
    let mut linked_needs = FxHashMap::default();
    let mut linked_requirements = FxHashMap::default();
    let mut linked_codec_needs = FxHashMap::default();
    let mut linked_templates = Vec::new();
    let mut linked_identities = Vec::new();
    for library in linked {
        let parts = library.into_linked();
        symbols.link(parts.linked.key, parts.symbols);
        keys.extend(parts.keys);
        linked_needs.extend(parts.needs);
        linked_requirements.extend(parts.requirements);
        linked_codec_needs.extend(parts.codec_needs);
        linked_templates.extend(parts.identity_templates);
        linked_identities.extend(parts.composed_identities);
        linked_crates.push(parts.linked);
        linked_island_only.extend(parts.island_only);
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
        absent,
        layout_demands: RefCell::default(),
        linked_needs,
        rebuilt_needs: RefCell::default(),
        linked_requirements,
        rebuilt_requirements: RefCell::default(),
        linked_codec_needs,
        identity_templates: RefCell::default(),
        linked_templates,
        linked_identities,
        host_items: RefCell::default(),
        translation,
        attribute_settings: RefCell::default(),
        integer_sites: RefCell::default(),
        computed: RefCell::default(),
        adt_projections: RefCell::default(),
        adt_contents: RefCell::default(),
        recorded_contents: RefCell::default(),
        recorded_projections: RefCell::default(),
        quiet: Cell::new(false),
        constructing: Cell::new(false),
        pinning: Cell::new(false),
        crossing_closures: RefCell::default(),
        closure_spans: RefCell::default(),
        valued_owners: RefCell::default(),
        plain_values: RefCell::default(),
        messages_walked: Cell::new(false),
        linked_crossing: RefCell::default(),
        messages_owner: Cell::new(None),
    };
    for module in &module_defs {
        resolver.current.set(resolver.module_of(*module));
        items::declare_items(&resolver, *module);
    }
    resolver.current.set(None);
    (resolver, module_defs)
}
