//! What a crate reaches of the dependencies it links, and whether that reaches their islands.

use std::collections::BTreeSet;

use rydshift_ir::island::home::reaches_island_functions;
use rydshift_ir::reach::{
    instance_uses, item_uses, reach_units, reached_dependency_units, registration_uses,
};
use rydshift_ir::symbol::SymbolId;
use rydshift_ir::{Crate, Origin};

/// What the crate's items use of the dependencies it links.
pub(super) fn dependency_roots(krate: &Crate) -> BTreeSet<SymbolId> {
    let mut used: BTreeSet<SymbolId> = krate
        .modules
        .iter()
        .flat_map(|module| &module.items)
        .flat_map(item_uses)
        .chain(registration_uses(krate))
        .collect();
    // What the crate registers of the instances it makes of its own generic functions.
    for unit in krate
        .modules
        .iter()
        .flat_map(|module| &module.items)
        .flat_map(reach_units)
    {
        used.extend(instance_uses(
            &krate.closure_instances,
            &krate.value_instances,
            &unit.declared,
        ));
    }
    used.retain(|symbol| {
        krate
            .linked_crate(symbol.krate)
            .is_some_and(|linked| linked.origin != Origin::Package)
    });
    used
}

/// Whether the crate reaches, through the dependencies generated in the build, a function one
/// of them sets aside for an island, which the crate's island then holds.
pub(super) fn reaches_dependency_islands(krate: &Crate) -> bool {
    let reached = reached_dependency_units(krate, dependency_roots(krate));
    krate
        .linked
        .iter()
        .filter(|linked| matches!(linked.origin, Origin::Dependency { .. }))
        .any(|linked| {
            reaches_island_functions(
                linked.modules.iter().flat_map(|module| &module.items),
                &reached,
            )
        })
}
