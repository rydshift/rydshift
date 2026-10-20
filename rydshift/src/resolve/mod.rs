//! The resolve stage: rustc's analysis of a crate becomes the Rydshift IR. This is the only
//! code that reads rustc; everything it learns that a back end needs goes into the IR.

mod body;
mod calls;
pub mod classify;
mod closures;
pub mod deferred;
mod expr;
mod for_loops;
pub mod format;
mod generics;
mod items;
mod layouts;
mod literals;
mod paths;
mod selection;
pub mod spans;
mod types;

use std::cell::{Cell, Ref, RefCell};
use std::collections::{BTreeMap, BTreeSet};

use rustc_data_structures::fx::FxHashMap;
use rustc_hir::def::DefKind;
use rustc_hir::def_id::{CRATE_DEF_ID, DefId, LOCAL_CRATE, LocalDefId};
use rustc_middle::ty::{TyCtxt, TypingEnv};
use rustc_span::{ErrorGuaranteed, Span};

use crate::ir::adt::Representation;
use crate::ir::island::{IslandHome, has_island_functions};
use crate::ir::item::Item;
use crate::ir::need::Need;
use crate::ir::operator::Overflow;
use crate::ir::std_item::web::is_host_item;
use crate::ir::symbol::{CrateKey, ModuleId, SpanId, SymbolId, SymbolTable};
use crate::ir::{Crate, CrateKind, Entry, Linked, Module, Origin};
use crate::island::classification::Hosting;
use crate::island::select::{Export, Rejection};
use crate::link::{Failure, ItemKey, ItemPath, Library, PortableNeed};
use body::proofs::bounds::termination;
use deferred::{Deferred, Errors};
use layouts::{LayoutDemands, LayoutNeed};
use spans::SpanTable;

/// What resolving a crate produces: the modules that resolved completely, and whether any
/// did not.
pub struct Resolution {
    pub krate: Crate,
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
}

pub struct Resolver<'tcx> {
    pub tcx: TyCtxt<'tcx>,
    /// The items that are not translated; none of them is resolved.
    set_aside: BTreeSet<SymbolId>,
    /// The items set aside that are reached through an export of an island.
    islands: BTreeMap<SymbolId, Export>,
    /// The types set aside whose values stay in the island, and the export that drops one.
    opaque: BTreeMap<SymbolId, Option<String>>,
    spans: RefCell<SpanTable>,
    symbols: RefCell<SymbolTable>,
    symbol_ids: RefCell<FxHashMap<DefId, SymbolId>>,
    /// The items of the crates the crate links, by their keys.
    linked: FxHashMap<ItemKey, SymbolId>,
    /// The crates the crate links, as each resolved itself.
    linked_crates: Vec<Linked>,
    module_ids: FxHashMap<LocalDefId, ModuleId>,
    /// The module being resolved, which an error is charged to.
    current: Cell<Option<ModuleId>>,
    /// The item being resolved, whose bounds hold while its types are resolved.
    owner: Cell<Option<DefId>>,
    /// Modules with something the IR cannot express; they are left out of the crate.
    failed_modules: RefCell<BTreeSet<ModuleId>>,
    failure: Cell<Option<ErrorGuaranteed>>,
    /// Whether what cannot be translated is reported, or kept with its item.
    errors: Errors,
    deferred: RefCell<Deferred>,
    /// The items of linked crates that cannot be translated, by the index of their failure.
    linked_failures: BTreeMap<SymbolId, usize>,
    linked_failure_list: Vec<Failure>,
    /// The items the published translation of the crate does not have.
    absent: BTreeSet<ItemPath>,
    /// What each site of the crate demands the layouts of (`layouts/`).
    layout_demands: RefCell<LayoutDemands<'tcx>>,
    /// The types each function and impl of a linked crate needs the layouts of, as its crate
    /// wrote them.
    linked_needs: FxHashMap<SymbolId, Vec<PortableNeed>>,
    /// Those rebuilt here, or what of them cannot be.
    rebuilt_needs: RefCell<FxHashMap<DefId, Result<Vec<LayoutNeed<'tcx>>, String>>>,
}

/// Restores the item that was being resolved before the one it was made for.
pub struct OwnerGuard<'r, 'tcx> {
    resolver: &'r Resolver<'tcx>,
    previous: Option<DefId>,
}

impl Drop for OwnerGuard<'_, '_> {
    fn drop(&mut self) {
        self.resolver.owner.set(self.previous);
    }
}

impl<'tcx> Resolver<'tcx> {
    /// Resolves `owner` until the guard is dropped.
    pub fn enter(&self, owner: DefId) -> OwnerGuard<'_, 'tcx> {
        OwnerGuard {
            resolver: self,
            previous: self.owner.replace(Some(owner)),
        }
    }

    /// The typing environment of the item being resolved.
    pub fn typing_env(&self) -> TypingEnv<'tcx> {
        match self.owner.get() {
            Some(owner) => TypingEnv::post_analysis(self.tcx, owner),
            None => TypingEnv::fully_monomorphized(),
        }
    }

    /// Reports something the IR cannot express. The module being resolved is left out of the
    /// crate, and the build fails once the rest is done.
    pub fn error(&self, span: Span, message: impl Into<String>) {
        if self.errors == Errors::Deferred {
            self.defer(span, self.owner.get(), message.into(), None, None);
            return;
        }
        self.failure
            .set(Some(self.tcx.dcx().span_err(span, message.into())));
        if let Some(module) = self.current.get() {
            self.failed_modules.borrow_mut().insert(module);
        }
    }

    /// Reports what is wrong with the crate as a whole, at no place in it.
    pub fn error_unplaced(&self, message: impl Into<String>) {
        if self.errors == Errors::Deferred {
            let root = self.tcx.def_span(CRATE_DEF_ID);
            self.defer(root, None, message.into(), None, None);
            return;
        }
        self.failure.set(Some(self.tcx.dcx().err(message.into())));
    }

    /// Reports a need met while resolving. Classification finds every need before anything
    /// is resolved and the item that has it is set aside or rejected then, so meeting one
    /// here is a defect of the classifier, and is said as one.
    pub fn need(&self, span: Span, need: Need) {
        self.error(
            span,
            format!(
                "rydshift: {} were not classified before resolution; this is a bug in rydshift",
                need.plural()
            ),
        );
    }

    /// Reports what selection could neither translate nor set aside. Its module is left out
    /// of the crate.
    pub fn reject(&self, rejection: &Rejection) {
        if self.errors == Errors::Deferred {
            let span = self.spans.borrow().get(rejection.span);
            self.defer_rejection(
                rejection.owner,
                span.unwrap_or_else(|| self.tcx.def_span(CRATE_DEF_ID)),
                rejection.message.clone(),
                rejection.help.clone(),
                rejection.note.clone(),
            );
            return;
        }
        let dcx = self.tcx.dcx();
        let mut diagnostic = match self.spans.borrow().get(rejection.span) {
            Some(span) => dcx.struct_span_err(span, rejection.message.clone()),
            None => dcx.struct_err(rejection.message.clone()),
        };
        if let Some(help) = &rejection.help {
            diagnostic.help(help.clone());
        }
        if let Some(note) = &rejection.note {
            diagnostic.note(note.clone());
        }
        self.failure.set(Some(diagnostic.emit_err()));
        self.failed_modules.borrow_mut().insert(rejection.module);
    }

    /// The resolver with `set_aside` as the items it does not resolve, of which `islands`
    /// are reached through an export and `opaque` are types whose values stay in the island.
    pub fn setting_aside(
        mut self,
        set_aside: BTreeSet<SymbolId>,
        islands: BTreeMap<SymbolId, Export>,
        opaque: BTreeMap<SymbolId, Option<String>>,
    ) -> Self {
        self.set_aside = set_aside;
        self.islands = islands;
        self.opaque = opaque;
        self
    }

    /// When `def_id` is a type whose values stay in the island: the export that drops one,
    /// if the island gives any.
    pub fn opaque(&self, def_id: DefId) -> Option<&Option<String>> {
        self.opaque.get(&self.symbol_of(def_id)?)
    }

    /// The export `def_id` is reached through, when it is an island.
    pub fn island(&self, def_id: DefId) -> Option<&Export> {
        self.islands.get(&self.symbol_of(def_id)?)
    }

    /// The items named so far.
    pub fn symbol_table(&self) -> Ref<'_, SymbolTable> {
        self.symbols.borrow()
    }

    /// Whether `def_id` is an item that is not translated.
    pub fn is_set_aside(&self, def_id: DefId) -> bool {
        self.symbol_of(def_id)
            .is_some_and(|symbol| self.set_aside.contains(&symbol))
    }

    pub fn span(&self, span: Span) -> SpanId {
        self.spans.borrow_mut().add(span)
    }

    /// The item `def_id` is: one of the crate's, or one of a crate it links.
    pub fn symbol_of(&self, def_id: DefId) -> Option<SymbolId> {
        let own = self.symbol_ids.borrow().get(&def_id).copied();
        own.or_else(|| self.linked_symbol(def_id))
    }

    fn linked_symbol(&self, def_id: DefId) -> Option<SymbolId> {
        if def_id.is_local() || self.linked.is_empty() {
            return None;
        }
        let symbol = self.linked.get(&item_key(self.tcx, def_id)).copied()?;
        // The platform provides what mirrors the browser API, not the crate that declares it.
        (!is_host_item(&paths::std_path(self.tcx, def_id))).then_some(symbol)
    }

    /// Reports `def_id` at `span` when it is a type of a crate the crate links whose values
    /// stay in that crate's island: only code set aside there reads, builds or matches its
    /// fields. Whether it was reported.
    pub fn reject_linked_fields(&self, def_id: DefId, span: Span) -> bool {
        let Some(symbol) = self.linked_symbol(def_id) else {
            return false;
        };
        let opaque = self
            .linked_crates
            .iter()
            .flat_map(|linked| &linked.modules)
            .flat_map(|module| &module.items)
            .any(|item| {
                matches!(item, Item::Adt(adt)
                    if adt.symbol == symbol
                        && matches!(adt.representation, Representation::Opaque(_)))
            });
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
fn item_path(tcx: TyCtxt<'_>, def_id: DefId) -> ItemPath {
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
    let mut linked_needs = FxHashMap::default();
    for library in linked {
        let parts = library.into_linked();
        symbols.link(parts.linked.key, parts.symbols);
        keys.extend(parts.keys);
        linked_needs.extend(parts.needs);
        linked_crates.push(parts.linked);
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
        islands: BTreeMap::new(),
        opaque: BTreeMap::new(),
        spans: RefCell::new(SpanTable::new(own)),
        symbols: RefCell::new(symbols),
        symbol_ids: RefCell::default(),
        linked: keys,
        linked_crates,
        module_ids,
        current: Cell::new(None),
        owner: Cell::new(None),
        failed_modules: RefCell::default(),
        failure: Cell::new(None),
        errors,
        deferred: RefCell::default(),
        linked_failures,
        linked_failure_list,
        absent,
        layout_demands: RefCell::default(),
        linked_needs,
        rebuilt_needs: RefCell::default(),
    };
    for module in &module_defs {
        resolver.current.set(resolver.module_of(*module));
        items::declare_items(&resolver, *module);
    }
    resolver.current.set(None);
    (resolver, module_defs)
}

/// Resolves the items the crate translates.
pub fn resolve_crate<'tcx>(
    resolver: Resolver<'tcx>,
    module_defs: &[LocalDefId],
    origin: Origin,
) -> Resolution {
    let tcx = resolver.tcx;
    let root = CRATE_DEF_ID;
    let mut modules: Vec<Module> = Vec::new();
    for module in module_defs {
        let Some(id) = resolver.module_of(*module) else {
            continue;
        };
        resolver.current.set(Some(id));
        modules.push(Module {
            id,
            path: module_path(tcx, *module),
            items: items::resolve_items(&resolver, *module),
        });
    }
    resolver.current.set(resolver.module_of(root));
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
    let settled = resolver.settle_layouts();
    let failures = match resolver.errors {
        Errors::Deferred => resolver.settle_failures(&mut modules),
        Errors::Reported => {
            resolver.reject_linked_failures(&modules);
            Vec::new()
        }
    };
    let failed = resolver.failed_modules.borrow().clone();
    modules.retain(|module| !failed.contains(&module.id));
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
    Resolution {
        failure: resolver.failure.get(),
        keys,
        failures,
        absent,
        needs: settled.needs,
        krate: Crate {
            name: tcx.crate_name(LOCAL_CRATE).to_string(),
            key: local_crate_key(tcx),
            origin,
            island: IslandHome::None,
            kind,
            overflow: if tcx.sess.overflow_checks() {
                Overflow::Checked
            } else {
                Overflow::Wrapping
            },
            modules,
            linked: resolver.linked_crates,
            symbols: resolver.symbols.into_inner(),
            layouts: settled.layouts,
        },
        spans: resolver.spans.into_inner(),
    }
}
