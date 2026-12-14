//! What a crate reaches of the dependencies it links, and whether that reaches their islands.

use std::collections::BTreeSet;

use rydshift_ir::reach::{
    ReachUnit, instance_uses, item_uses, reached_dependency_units, registration_uses,
};
use rydshift_ir::symbol::SymbolId;
use rydshift_ir::{Crate, Linked, Origin};

/// What the crate's items use of the dependencies it links, and what it re-exports of them. An item whose bodies were written out
/// uses what its declaration does and what its units do, which are what its bodies did.
pub(super) fn dependency_roots(krate: &Crate) -> BTreeSet<SymbolId> {
    let units: Vec<ReachUnit> = krate
        .modules
        .iter()
        .flat_map(|module| &module.items)
        .flat_map(|item| krate.held.units_of(item))
        .collect();
    let mut used: BTreeSet<SymbolId> = krate
        .modules
        .iter()
        .flat_map(|module| &module.items)
        .flat_map(item_uses)
        .chain(units.iter().flat_map(|unit| unit.uses.iter().copied()))
        .chain(registration_uses(krate))
        .chain(
            krate
                .modules
                .iter()
                .flat_map(|module| module.reexports.symbols()),
        )
        .collect();
    // What the crate registers of the instances it makes of its own generic functions.
    for unit in &units {
        used.extend(instance_uses(
            &krate.closure_instances,
            &krate.value_instances,
            &unit.declared,
        ));
    }
    used.retain(|symbol| {
        krate
            .linked_crate(symbol.krate)
            .is_some_and(|linked| !matches!(linked.origin, Origin::Package { .. }))
    });
    used
}

/// Whether the crate reaches, through the dependencies generated in the build, a function one
/// of them sets aside for an island, which the crate's island then holds. It holds every island
/// function of a published translation, whose code calls any of them.
pub(super) fn reaches_dependency_islands(krate: &Crate) -> bool {
    if krate.linked.iter().any(Linked::holds_published_island) {
        return true;
    }
    let reached = reached_dependency_units(krate, dependency_roots(krate));
    krate
        .linked
        .iter()
        .filter(|linked| matches!(linked.origin, Origin::Dependency { .. }))
        .any(|linked| {
            linked
                .island_symbols
                .iter()
                .any(|symbol| reached.contains(symbol))
        })
}
