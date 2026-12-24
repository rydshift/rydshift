//! Which items of a crate reach an island: its island functions, and what generated code lets go of
//! through one.

use std::collections::BTreeSet;

use super::classification::crossing::LentValues;
use crate::adt::Representation;
use crate::item::{Code, Function, Item};
use crate::symbol::SymbolId;

/// Whether any function of `items` is reached through an island.
pub fn has_island_functions<'item>(items: impl IntoIterator<Item = &'item Item>) -> bool {
    let is_island = |function: &Function| matches!(function.code, Code::Island(_));
    items.into_iter().any(|item| match item {
        Item::Function(function) => is_island(function),
        Item::Impl(implementation) => implementation.functions.iter().any(is_island),
        Item::Trait(trait_item) => trait_item
            .methods
            .iter()
            .filter_map(|method| method.default.as_ref())
            .any(is_island),
        Item::Adt(_) | Item::TypeAlias(_) | Item::Constant(_) => false,
    })
}

/// Whether any of `items` that `reached` names is an island function or holds one, counting
/// only the members `reached` names of an inherent impl.
pub fn reaches_island_functions<'item>(
    items: impl IntoIterator<Item = &'item Item>,
    reached: &BTreeSet<SymbolId>,
) -> bool {
    island_symbols(items)
        .iter()
        .any(|symbol| reached.contains(symbol))
}

/// Whether any of `items` that `reached` names is a type the island holds whose values generated
/// code lets go of through it, which the crate's code calls the island to drop.
pub fn releases_island_values<'item>(
    items: impl IntoIterator<Item = &'item Item>,
    reached: &BTreeSet<SymbolId>,
) -> bool {
    items.into_iter().any(|item| {
        matches!(item, Item::Adt(adt)
            if reached.contains(&adt.symbol)
                && matches!(&adt.representation, Representation::Opaque(opaque)
                    if opaque.drop.is_some()))
    })
}

/// Whether a call of an island function of `items` says where the shared references it gives back
/// refer.
pub fn gives_placed_values<'item>(items: impl IntoIterator<Item = &'item Item>) -> bool {
    items.into_iter().flat_map(Item::functions).any(|function| {
        matches!(&function.code, Code::Island(island)
            if island
                .reached
                .exports()
                .any(|export| export.lent_values == LentValues::Placed))
    })
}

/// The symbols of `items` by which a crate reaches an island function: an inherent impl's island
/// functions, and every other item that is one or holds one.
pub fn island_symbols<'item>(items: impl IntoIterator<Item = &'item Item>) -> Vec<SymbolId> {
    let mut symbols = Vec::new();
    for item in items {
        match item {
            Item::Impl(implementation) if implementation.trait_ref.is_none() => {
                symbols.extend(
                    implementation
                        .functions
                        .iter()
                        .filter(|function| matches!(function.code, Code::Island(_)))
                        .map(|function| function.symbol),
                );
            }
            Item::Adt(_)
            | Item::TypeAlias(_)
            | Item::Constant(_)
            | Item::Function(_)
            | Item::Trait(_)
            | Item::Impl(_) => {
                if has_island_functions(std::iter::once(item)) {
                    symbols.push(item.symbol());
                }
            }
        }
    }
    symbols
}
