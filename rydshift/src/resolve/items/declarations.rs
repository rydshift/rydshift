//! Symbol declarations made before item bodies are resolved.

use rustc_hir::def_id::LocalDefId;

use super::super::Resolver;
use crate::ir::symbol::{ModuleId, Symbol};

pub(super) fn declare_symbol(resolver: &Resolver<'_>, module: ModuleId, def_id: LocalDefId) {
    let tcx = resolver.tcx;
    let symbol = resolver.symbols.borrow_mut().add(Symbol {
        name: tcx.item_name(def_id.to_def_id()).to_string(),
        module,
        span: resolver.span(tcx.def_span(def_id)),
    });
    resolver
        .symbol_ids
        .borrow_mut()
        .insert(def_id.to_def_id(), symbol);
}

pub(super) fn declare_impl_symbol(resolver: &Resolver<'_>, module: ModuleId, def_id: LocalDefId) {
    let symbol = resolver.symbols.borrow_mut().add(Symbol {
        name: format!("impl{}", def_id.local_def_index.as_u32()),
        module,
        span: resolver.span(resolver.tcx.def_span(def_id)),
    });
    resolver
        .symbol_ids
        .borrow_mut()
        .insert(def_id.to_def_id(), symbol);
}
