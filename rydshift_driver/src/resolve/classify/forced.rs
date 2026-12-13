//! The items `rydshift.toml` sets aside for the island by name: each path matched against the
//! path every item of the crate is addressed by.

use std::collections::BTreeSet;

use rustc_hir::def::DefKind;
use rustc_hir::def_id::{CRATE_DEF_ID, LocalDefId};
use rustc_middle::ty::{GenericParamDefKind, TyCtxt};
use rydshift_ir::island::path::{Forced, ItemPath};
use rydshift_ir::symbol::SymbolId;

use super::crossing::proxies::values::is_values_module;
use crate::resolve::Resolver;

/// What `[island]` sets aside of a crate, and what is wrong with what it names.
#[derive(Default)]
pub(super) struct ForcedItems {
    pub symbols: BTreeSet<SymbolId>,
    pub errors: Vec<String>,
    /// Why each path that names nothing in the crate does.
    pub unnamed: Vec<String>,
}

/// The names an item is addressed by after the crate's: each module it is in, the type of the
/// impl or the trait it is in, the function it is written in, and its own. `None` for an item
/// in something that has no name of its own to address it through.
fn address(tcx: TyCtxt<'_>, def: LocalDefId) -> Option<Vec<String>> {
    let mut names = vec![tcx.opt_item_name(def.to_def_id())?.to_string()];
    let mut current = tcx.opt_local_parent(def)?;
    while current != CRATE_DEF_ID {
        let name = match tcx.def_kind(current) {
            DefKind::Impl { .. } => {
                let implemented = tcx
                    .type_of(current)
                    .instantiate_identity()
                    .skip_normalization();
                tcx.item_name(implemented.ty_adt_def()?.did()).to_string()
            }
            _ => tcx.opt_item_name(current.to_def_id())?.to_string(),
        };
        names.push(name);
        current = tcx.opt_local_parent(current)?;
    }
    names.reverse();
    Some(names)
}

/// Why the item `def`, which a path names, cannot be set aside by name.
fn unaddressable(tcx: TyCtxt<'_>, def: LocalDefId) -> Option<&'static str> {
    let parent = tcx.local_parent(def);
    match tcx.def_kind(def) {
        DefKind::Fn | DefKind::AssocFn => {}
        DefKind::Const | DefKind::AssocConst => return Some("it is a constant"),
        DefKind::Static { .. } => return Some("it is a static"),
        _ => return Some("it is not a function"),
    }
    if matches!(tcx.def_kind(parent), DefKind::Trait) {
        return Some("it is a method its trait provides");
    }
    if matches!(
        tcx.def_kind(parent),
        DefKind::Fn | DefKind::AssocFn | DefKind::Closure
    ) {
        return Some("it is declared in a function");
    }
    // A method takes the parameters of its impl too; a function of a module has only its own.
    let impl_params = match tcx.def_kind(parent) {
        DefKind::Impl { .. } => tcx.generics_of(parent).own_params.as_slice(),
        _ => &[],
    };
    let generic = tcx
        .generics_of(def)
        .own_params
        .iter()
        .chain(impl_params)
        .any(|param| !matches!(param.kind, GenericParamDefKind::Lifetime));
    generic.then_some("it is generic")
}

/// The items of the crate `paths` names, and why a path names nothing it can set aside.
pub(super) fn forced_items(resolver: &Resolver<'_>, forced: &Forced) -> ForcedItems {
    let tcx = resolver.tcx;
    let mut items = ForcedItems::default();
    // Every function the driver wrote for the island values is an island function, generic or
    // not; the methods of their impls are the program's.
    for def in tcx.hir_crate_items(()).definitions() {
        let in_values = tcx
            .opt_local_parent(def)
            .is_some_and(|parent| is_values_module(tcx, parent));
        if in_values && tcx.def_kind(def) == DefKind::Fn {
            items.symbols.extend(resolver.symbol_of(def.to_def_id()));
        }
    }
    if forced.is_empty() {
        return items;
    }
    let addressed: Vec<(LocalDefId, Vec<String>)> = tcx
        .hir_crate_items(())
        .definitions()
        .filter_map(|def| Some((def, address(tcx, def)?)))
        .collect();
    let named = |path: &ItemPath| -> Vec<LocalDefId> {
        addressed
            .iter()
            .filter(|(_, names)| *names == path.segments)
            .map(|(def, _)| *def)
            .collect()
    };
    for path in &forced.functions {
        let found: Vec<LocalDefId> = named(path)
            .into_iter()
            .filter(|def| tcx.def_kind(*def) != DefKind::Mod)
            .collect();
        match found.as_slice() {
            [] => items.unnamed.push(format!(
                "rydshift: `[island]` sets `{path}` aside, and the crate has no function of that path"
            )),
            [def] => match unaddressable(tcx, *def) {
                Some(reason) => items.errors.push(format!(
                    "rydshift: `[island]` sets `{path}` aside, and it cannot be set aside by name: {reason}"
                )),
                None => items.symbols.extend(resolver.symbol_of(def.to_def_id())),
            },
            several => items.errors.push(format!(
                "rydshift: `[island]` sets `{path}` aside, and {} items have that path",
                several.len()
            )),
        }
    }
    for path in &forced.modules {
        let Some(module) = named(path)
            .into_iter()
            .find(|def| tcx.def_kind(*def) == DefKind::Mod)
        else {
            items.unnamed.push(format!(
                "rydshift: `[island]` sets `{path}` aside, and the crate has no module of that path"
            ));
            continue;
        };
        // Every function and method in the module, and in the modules in it.
        for (def, _) in &addressed {
            let in_module =
                std::iter::successors(Some(*def), |current| tcx.opt_local_parent(*current))
                    .any(|ancestor| ancestor == module);
            if in_module
                && matches!(tcx.def_kind(*def), DefKind::Fn | DefKind::AssocFn)
                && !matches!(tcx.def_kind(tcx.local_parent(*def)), DefKind::Trait)
            {
                items.symbols.extend(resolver.symbol_of(def.to_def_id()));
            }
        }
    }
    items
}
