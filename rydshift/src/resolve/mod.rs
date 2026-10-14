//! The resolve stage: rustc's analysis of a crate becomes the Rydshift IR. This is the only
//! code that reads rustc; everything it learns that a back end needs goes into the IR.

mod body;
mod calls;
pub mod classify;
mod closures;
mod expr;
mod for_loops;
pub mod format;
mod generics;
mod items;
mod literals;
mod paths;
mod selection;
mod types;

use std::cell::{Cell, Ref, RefCell};
use std::collections::{BTreeMap, BTreeSet};

use rustc_data_structures::fx::FxHashMap;
use rustc_hir::def::DefKind;
use rustc_hir::def_id::{CRATE_DEF_ID, DefId, LOCAL_CRATE, LocalDefId};
use rustc_middle::ty::{TyCtxt, TypingEnv};
use rustc_span::{DUMMY_SP, ErrorGuaranteed, Span};

use crate::ir::adt::Representation;
use crate::ir::item::Item;
use crate::ir::need::Need;
use crate::ir::operator::Overflow;
use crate::ir::symbol::{ModuleId, SpanId, SymbolId, SymbolTable};
use crate::ir::{Crate, CrateKind, Entry, Module};
use crate::island::select::{Export, Rejection};
use crate::link::{ItemKey, Library};
use body::proofs::bounds::termination;

/// The source positions the IR refers to by `SpanId`.
#[derive(Default)]
pub struct SpanTable {
    spans: Vec<Span>,
}

impl SpanTable {
    /// A table whose first `count` ids are positions of another session: the library's,
    /// which are nowhere in this one.
    fn after(count: usize) -> Self {
        SpanTable {
            spans: vec![DUMMY_SP; count],
        }
    }

    fn add(&mut self, span: Span) -> SpanId {
        self.spans.push(span);
        SpanId(self.spans.len().saturating_sub(1))
    }

    pub fn get(&self, id: SpanId) -> Option<Span> {
        self.spans.get(id.0).copied()
    }

    pub fn len(&self) -> usize {
        self.spans.len()
    }
}

/// What resolving a crate produces: the modules that resolved completely, and whether any
/// did not.
pub struct Resolution {
    pub krate: Crate,
    pub spans: SpanTable,
    pub failure: Option<ErrorGuaranteed>,
    /// How many modules the crate has, those left out included.
    pub module_count: usize,
    /// The key of each item of the crate, by which the crates that use it find it.
    pub keys: Vec<(ItemKey, SymbolId)>,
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
    /// The items of the library the crate links, by their keys.
    linked: FxHashMap<ItemKey, SymbolId>,
    /// The library's modules, as the library resolved them.
    library: Vec<Module>,
    module_ids: FxHashMap<LocalDefId, ModuleId>,
    /// The module being resolved, which an error is charged to.
    current: Cell<Option<ModuleId>>,
    /// The item being resolved, whose bounds hold while its types are resolved.
    owner: Cell<Option<DefId>>,
    /// Modules with something the IR cannot express; they are left out of the crate.
    failed_modules: RefCell<BTreeSet<ModuleId>>,
    failure: Cell<Option<ErrorGuaranteed>>,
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
        self.failure
            .set(Some(self.tcx.dcx().span_err(span, message.into())));
        if let Some(module) = self.current.get() {
            self.failed_modules.borrow_mut().insert(module);
        }
    }

    /// Reports what is wrong with the crate as a whole, at no place in it.
    pub fn error_unplaced(&self, message: impl Into<String>) {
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

    /// The item `def_id` is: one of the crate's, or one of the library it links.
    pub fn symbol_of(&self, def_id: DefId) -> Option<SymbolId> {
        let own = self.symbol_ids.borrow().get(&def_id).copied();
        own.or_else(|| self.linked_symbol(def_id))
    }

    fn linked_symbol(&self, def_id: DefId) -> Option<SymbolId> {
        if def_id.is_local() || self.linked.is_empty() {
            return None;
        }
        self.linked.get(&item_key(self.tcx, def_id)).copied()
    }

    /// Reports `def_id` at `span` when it is a type of the library the crate links whose values
    /// stay in the library's island: only code set aside there reads, builds or matches its
    /// fields. Whether it was reported.
    pub fn reject_linked_fields(&self, def_id: DefId, span: Span) -> bool {
        let Some(symbol) = self.linked_symbol(def_id) else {
            return false;
        };
        let opaque = self
            .library
            .iter()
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

    /// Whether `def_id` is code the package wrote, translated here or with the library the
    /// crate links, rather than the standard library's.
    pub fn is_user(&self, def_id: DefId) -> bool {
        def_id.is_local() || self.linked_symbol(def_id).is_some()
    }

    fn module_of(&self, module: LocalDefId) -> Option<ModuleId> {
        self.module_ids.get(&module).copied()
    }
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

/// Names the modules and items of the crate rustc has analysed, in the order the modules are
/// resolved in. Nothing is resolved yet.
pub fn declare_crate(tcx: TyCtxt<'_>, library: Option<Library>) -> (Resolver<'_>, Vec<LocalDefId>) {
    let root = CRATE_DEF_ID;
    let mut module_defs: Vec<LocalDefId> = vec![root];
    module_defs.extend(
        tcx.hir_crate_items(())
            .definitions()
            .filter(|def_id| *def_id != root && tcx.def_kind(*def_id) == DefKind::Mod),
    );
    module_defs.sort_by_key(|module| module_path(tcx, *module));
    // The library's items keep the ids it gave them; the crate's own come after them.
    let (symbols, spans, linked, library_modules, first_module) = match library {
        Some(library) => (
            library.krate.symbols,
            SpanTable::after(library.spans),
            library.keys.into_iter().collect(),
            library.krate.modules,
            library.modules,
        ),
        None => (
            SymbolTable::default(),
            SpanTable::default(),
            FxHashMap::default(),
            Vec::new(),
            0,
        ),
    };
    let module_ids = module_defs
        .iter()
        .enumerate()
        .map(|(index, module)| (*module, ModuleId(first_module.saturating_add(index))))
        .collect();
    let resolver = Resolver {
        tcx,
        set_aside: BTreeSet::new(),
        islands: BTreeMap::new(),
        opaque: BTreeMap::new(),
        spans: RefCell::new(spans),
        symbols: RefCell::new(symbols),
        symbol_ids: RefCell::default(),
        linked,
        library: library_modules,
        module_ids,
        current: Cell::new(None),
        owner: Cell::new(None),
        failed_modules: RefCell::default(),
        failure: Cell::new(None),
    };
    for module in &module_defs {
        resolver.current.set(resolver.module_of(*module));
        items::declare_items(&resolver, *module);
    }
    resolver.current.set(None);
    (resolver, module_defs)
}

/// Resolves the items the crate translates.
pub fn resolve_crate<'tcx>(resolver: Resolver<'tcx>, module_defs: &[LocalDefId]) -> Resolution {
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
    let failed = resolver.failed_modules.borrow().clone();
    modules.retain(|module| !failed.contains(&module.id));
    let keys = resolver
        .symbol_ids
        .borrow()
        .iter()
        .map(|(def_id, symbol)| (item_key(tcx, *def_id), *symbol))
        .collect();
    let module_count = resolver.module_ids.len();
    Resolution {
        failure: resolver.failure.get(),
        module_count,
        keys,
        krate: Crate {
            name: tcx.crate_name(LOCAL_CRATE).to_string(),
            kind,
            overflow: if tcx.sess.overflow_checks() {
                Overflow::Checked
            } else {
                Overflow::Wrapping
            },
            modules,
            library: resolver.library,
            symbols: resolver.symbols.into_inner(),
        },
        spans: resolver.spans.into_inner(),
    }
}
