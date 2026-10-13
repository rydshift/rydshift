//! The resolve stage: rustc's analysis of a crate becomes the Rydshift IR. This is the only
//! code that reads rustc; everything it learns that a back end needs goes into the IR.

mod body;
mod calls;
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

use std::cell::{Cell, RefCell};
use std::collections::BTreeSet;

use rustc_data_structures::fx::FxHashMap;
use rustc_hir::def::DefKind;
use rustc_hir::def_id::{CRATE_DEF_ID, DefId, LOCAL_CRATE, LocalDefId};
use rustc_middle::ty::{TyCtxt, TypingEnv};
use rustc_span::{ErrorGuaranteed, Span};

use crate::ir::operator::Overflow;
use crate::ir::symbol::{ModuleId, SpanId, SymbolId, SymbolTable};
use crate::ir::{Crate, CrateKind, Module};
use crate::pipeline::Wasm;
use body::proofs::bounds::termination_proof;

/// The source positions the IR refers to by `SpanId`.
#[derive(Default)]
pub struct SpanTable {
    spans: Vec<Span>,
}

impl SpanTable {
    fn add(&mut self, span: Span) -> SpanId {
        self.spans.push(span);
        SpanId(self.spans.len().saturating_sub(1))
    }

    pub fn get(&self, id: SpanId) -> Option<Span> {
        self.spans.get(id.0).copied()
    }
}

/// What resolving a crate produces: the modules that resolved completely, and whether any
/// did not.
pub struct Resolution {
    pub krate: Crate,
    pub spans: SpanTable,
    pub failure: Option<ErrorGuaranteed>,
}

pub struct Resolver<'tcx> {
    pub tcx: TyCtxt<'tcx>,
    wasm: Wasm,
    spans: RefCell<SpanTable>,
    symbols: RefCell<SymbolTable>,
    symbol_ids: RefCell<FxHashMap<DefId, SymbolId>>,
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

    /// Reports a construct that only a future WebAssembly island can represent exactly.
    pub fn requires_wasm(&self, span: Span, what: &str) {
        if self.wasm == Wasm::Enabled {
            self.error(
                span,
                format!("rydshift: {what} need a wasm island, which is not implemented"),
            );
            return;
        }
        let mut diagnostic = self.tcx.dcx().struct_span_err(
            span,
            format!(
                "rydshift: Rust code too complex to compile without wasm ({what}): opt in to wasm, or simplify the code or its dependencies"
            ),
        );
        diagnostic.help("set `wasm = true` in rydshift.toml, or pass `--wasm`");
        self.failure.set(Some(diagnostic.emit_err()));
        if let Some(module) = self.current.get() {
            self.failed_modules.borrow_mut().insert(module);
        }
    }

    pub fn span(&self, span: Span) -> SpanId {
        self.spans.borrow_mut().add(span)
    }

    pub fn symbol_of(&self, def_id: DefId) -> Option<SymbolId> {
        self.symbol_ids.borrow().get(&def_id).copied()
    }

    fn module_of(&self, module: LocalDefId) -> Option<ModuleId> {
        self.module_ids.get(&module).copied()
    }
}

/// The path of a module from the crate root.
fn module_path(tcx: TyCtxt<'_>, module: LocalDefId) -> Vec<String> {
    tcx.def_path(module.to_def_id())
        .data
        .iter()
        .map(|component| component.data.to_string())
        .collect()
}

/// Resolves the crate rustc has analysed.
pub fn resolve_crate(tcx: TyCtxt<'_>, wasm: Wasm) -> Resolution {
    let root = CRATE_DEF_ID;
    let mut module_defs: Vec<LocalDefId> = vec![root];
    module_defs.extend(
        tcx.hir_crate_items(())
            .definitions()
            .filter(|def_id| *def_id != root && tcx.def_kind(*def_id) == DefKind::Mod),
    );
    module_defs.sort_by_key(|module| module_path(tcx, *module));
    let module_ids = module_defs
        .iter()
        .enumerate()
        .map(|(index, module)| (*module, ModuleId(index)))
        .collect();
    let resolver = Resolver {
        tcx,
        wasm,
        spans: RefCell::default(),
        symbols: RefCell::default(),
        symbol_ids: RefCell::default(),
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
    let mut modules: Vec<Module> = Vec::new();
    for module in &module_defs {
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
        Some((main, _)) => match resolver.symbol_of(main) {
            Some(entry) => CrateKind::Binary {
                entry,
                failure: termination_proof(&resolver, main).map(Box::new),
            },
            None => {
                resolver.error(
                    tcx.def_span(main),
                    "rydshift: the entry function is not an item",
                );
                CrateKind::Library
            }
        },
        None => CrateKind::Library,
    };
    let failed = resolver.failed_modules.borrow().clone();
    modules.retain(|module| !failed.contains(&module.id));
    Resolution {
        failure: resolver.failure.get(),
        krate: Crate {
            name: tcx.crate_name(LOCAL_CRATE).to_string(),
            kind,
            overflow: if tcx.sess.overflow_checks() {
                Overflow::Checked
            } else {
                Overflow::Wrapping
            },
            modules,
            symbols: resolver.symbols.into_inner(),
        },
        spans: resolver.spans.into_inner(),
    }
}
