//! A static that holds state is one value of the program: where island code names it, the
//! island holds it, and everything that names it runs there.

use std::collections::{BTreeMap, BTreeSet};

use super::super::classification::refusals::CannotCross;
use super::super::classification::{Classification, Owner};
use super::Rejection;
use crate::symbol::{SymbolId, SymbolTable};

/// Sets aside every static that holds state which a set-aside item names, and every item that
/// names one: such a static is one value of the program, which the island holds once island
/// code names it, so whatever else names it runs in the island too. A method of a trait's impl
/// is no function translated code calls, so the type it is an impl for is set aside with it:
/// its values stay in the island, where the method runs. A thread drops its `thread_local!`
/// values in one list, so once the island holds one that has a destructor it holds them all.
pub(super) fn share_state(classification: &Classification, set_aside: &mut BTreeSet<SymbolId>) {
    loop {
        let before = set_aside.len();
        if classification
            .thread_local_drops
            .iter()
            .any(|key| set_aside.contains(key))
        {
            set_aside.extend(classification.thread_local_drops.iter().copied());
        }
        // Every item that names a static the island holds, those set aside before as well as
        // those this pass takes: an impl's type goes with its method however the method came.
        let sharing: BTreeSet<SymbolId> = classification
            .stateful
            .iter()
            .filter(|(static_item, named)| {
                set_aside.contains(static_item)
                    || named
                        .iter()
                        .any(|by| matches!(by, Owner::Item(item) if set_aside.contains(item)))
            })
            .flat_map(|(static_item, named)| {
                std::iter::once(*static_item).chain(named.iter().filter_map(|by| match by {
                    Owner::Item(item) => Some(*item),
                    Owner::Module(_) => None,
                }))
            })
            .collect();
        let implemented: Vec<SymbolId> = classification
            .trait_impls
            .iter()
            .filter(|(_, items)| !items.is_disjoint(&sharing))
            .map(|(adt, _)| *adt)
            .collect();
        set_aside.extend(sharing);
        set_aside.extend(implemented);
        if set_aside.len() == before {
            return;
        }
    }
}

/// A static that holds state, and that both set-aside items and translated code name: code of
/// a module, which cannot be set aside, or an item that cannot be an island function. Each
/// side would hold a copy of its own, where the program has one. Gives the rejections, and the
/// refused items they say why of.
pub(super) fn shared_state(
    classification: &Classification,
    set_aside: &BTreeSet<SymbolId>,
    refused: &BTreeMap<SymbolId, CannotCross>,
    root_of: impl Fn(SymbolId) -> SymbolId,
    symbols: &SymbolTable,
) -> (Vec<Rejection>, BTreeSet<SymbolId>) {
    let mut rejections = Vec::new();
    let mut explained = BTreeSet::new();
    for (static_item, named) in &classification.stateful {
        let in_island = set_aside.contains(static_item)
            || named
                .iter()
                .any(|by| matches!(by, Owner::Item(item) if set_aside.contains(item)));
        if !in_island {
            continue;
        }
        let Some(symbol) = symbols.get(*static_item) else {
            continue;
        };
        for by in named {
            let reason = match by {
                Owner::Module(_) => None,
                // An item that cannot be an island function is said so of once, by its own
                // name, however many statics it names: a macro's call site is a static of its
                // own, inside the function that calls it.
                Owner::Item(item) => match refused.get(&root_of(*item)) {
                    Some(_) if explained.contains(&root_of(*item)) => continue,
                    Some(reason) => {
                        explained.insert(root_of(*item));
                        Some((root_of(*item), reason))
                    }
                    None => continue,
                },
            };
            let message = match reason {
                None => format!(
                    "rydshift: the static `{}` holds state, and both island code and translated code reach it: each would hold a copy of its own",
                    symbol.name
                ),
                Some((item, reason)) => format!(
                    "rydshift: the static `{}` holds state that island code reaches, so `{}`, which names it, runs in the island, and it cannot be an island function: {reason}",
                    symbol.name,
                    symbols
                        .get(item)
                        .map_or("an item", |named| named.name.as_str())
                ),
            };
            rejections.push(Rejection {
                owner: Owner::Item(*static_item),
                span: symbol.span,
                module: symbol.module,
                message,
                help: None,
                note: None,
            });
        }
    }
    (rejections, explained)
}
