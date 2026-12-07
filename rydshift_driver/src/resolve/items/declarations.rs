//! Symbol declarations made before item bodies are resolved.

use rustc_hir::def_id::LocalDefId;
use rydshift_ir::symbol::{ModuleId, Symbol};

use super::super::Resolver;
use crate::resolve::classify::crossing::proxies::opaque_return;

pub(super) fn declare_symbol(resolver: &Resolver<'_>, module: ModuleId, def_id: LocalDefId) {
    let tcx = resolver.tcx;
    let symbol = resolver.symbols.borrow_mut().add(Symbol {
        name: tcx.item_name(def_id.to_def_id()).to_string(),
        module,
        span: resolver.span(tcx.def_span(def_id)),
    });
    resolver.name_symbol(def_id.to_def_id(), symbol);
}

/// The associated type rustc makes of what a trait's method, or an impl's of it, gives as an
/// `impl Trait`, which has no name: the translation's prefix, the method's name and the type's
/// place among the method's, so no name of the program's is it and a trait's and an impl's agree.
pub(super) fn declare_opaque_return_symbol(
    resolver: &Resolver<'_>,
    module: ModuleId,
    def_id: LocalDefId,
) {
    let tcx = resolver.tcx;
    let item = tcx.associated_item(def_id.to_def_id());
    let place = opaque_return(&item).and_then(|method| {
        tcx.associated_items(item.container_id(tcx))
            .in_definition_order()
            .filter(|other| opaque_return(other) == Some(method))
            .position(|other| other.def_id == item.def_id)
            .map(|place| (method, place))
    });
    let Some((method, place)) = place else {
        resolver.error(
            tcx.def_span(def_id),
            "rydshift: an `impl Trait` a method gives that is none of the method's",
        );
        return;
    };
    let symbol = resolver.symbols.borrow_mut().add(Symbol {
        name: format!("__rydshift_{}_{place}", tcx.item_name(method)),
        module,
        span: resolver.span(tcx.def_span(def_id)),
    });
    resolver.name_symbol(def_id.to_def_id(), symbol);
}

/// An impl, named by its place among its module's impls: what other modules of the build hold
/// leaves its name, and the code that names it, as it is.
pub(super) fn declare_impl_symbol(
    resolver: &Resolver<'_>,
    module: ModuleId,
    def_id: LocalDefId,
    place: usize,
) {
    let symbol = resolver.symbols.borrow_mut().add(Symbol {
        name: format!("impl{place}"),
        module,
        span: resolver.span(resolver.tcx.def_span(def_id)),
    });
    resolver.name_symbol(def_id.to_def_id(), symbol);
}
