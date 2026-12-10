//! The types whose values stay in the island: which of them translated code sees, and what
//! reaches their representation without being able to be an island function.

use std::collections::{BTreeMap, BTreeSet};

use super::super::classification::refusals::CannotCross;
use super::super::classification::{Classification, Owner};
use super::{Rejection, follow};
use crate::need::Need;
use crate::symbol::{SymbolId, SymbolTable};

/// The impls of traits for the types of `opaque` that translated code does not see, and what
/// is in them: only what holds a value of a type, or names it, reaches such an impl. And the
/// destructor of every type of `opaque`, which the island runs when it drops a value. These
/// are the island's alone.
pub(super) fn internal_methods(
    classification: &Classification,
    opaque: &BTreeSet<SymbolId>,
    visible: &BTreeSet<SymbolId>,
) -> BTreeSet<SymbolId> {
    let unseen = opaque
        .iter()
        .filter(|adt| !visible.contains(adt))
        .filter_map(|adt| classification.trait_impls.get(adt));
    let destructors = opaque
        .iter()
        .filter_map(|adt| classification.destructors.get(adt));
    unseen.chain(destructors).flatten().copied().collect()
}

/// The types of `opaque` that translated code sees, with `set_aside` set aside: those code
/// outside the crate can name, and those something translated has a value of. The methods of
/// a trait's impl for a type translated code does not see are not translated, so what they
/// have values of is not seen through them.
pub(super) fn visible_types(
    classification: &Classification,
    opaque: &BTreeSet<SymbolId>,
    set_aside: &BTreeSet<SymbolId>,
) -> BTreeSet<SymbolId> {
    // What only island code names is not translated either.
    let mut island = set_aside.clone();
    follow(classification, &mut island);
    let mut visible: BTreeSet<SymbolId> = opaque
        .iter()
        .filter(|adt| matches!(classification.handles.get(adt), Some(Ok(handle)) if handle.exposed))
        .copied()
        .collect();
    loop {
        let internal = internal_methods(classification, opaque, &visible);
        let translated = |owner: &Owner| match owner {
            Owner::Item(item) => !island.contains(item) && !internal.contains(item),
            Owner::Module(_) => true,
        };
        // A type no handle can hold a value of never gives translated code one, whatever
        // names it.
        let seen: BTreeSet<SymbolId> = opaque
            .iter()
            .filter(|adt| !visible.contains(adt))
            .filter(|adt| matches!(classification.handles.get(adt), Some(Ok(_))))
            .filter(|adt| {
                classification
                    .mentions
                    .get(adt)
                    .is_some_and(|owners| owners.iter().any(translated))
            })
            .copied()
            .collect();
        if seen.is_empty() {
            return visible;
        }
        visible.extend(seen);
    }
}

/// An error for each item set aside for reaching the representation of a type of `opaque`
/// that cannot be an island function, which translated code reaches, and which has no need of
/// its own reported: at the place it first reaches the representation.
pub(super) fn representation_rejections(
    classification: &Classification,
    opaque: &BTreeSet<SymbolId>,
    refused: &BTreeMap<SymbolId, CannotCross>,
    reported: &BTreeSet<SymbolId>,
    root_of: impl Fn(SymbolId) -> SymbolId,
    symbols: &SymbolTable,
) -> Vec<Rejection> {
    let mut rejected: BTreeSet<SymbolId> = BTreeSet::new();
    let mut rejections = Vec::new();
    for adt in opaque {
        let Some(owners) = classification.representations.get(adt) else {
            continue;
        };
        for (owner, span) in owners {
            let Owner::Item(symbol) = owner else {
                continue;
            };
            let root = root_of(*symbol);
            let (Some(reason), Some(item)) = (refused.get(&root), symbols.get(root)) else {
                continue;
            };
            if reported.contains(&root) || !rejected.insert(root) {
                continue;
            }
            let kept = symbols
                .get(*adt)
                .map_or("a type", |symbol| symbol.name.as_str());
            rejections.push(Rejection {
                owner: Owner::Item(root),
                span: *span,
                module: item.module,
                message: format!(
                    "rydshift: the values of `{kept}` stay in the island, and `{}` cannot be an island function to reach into one: {reason}",
                    item.name
                ),
                help: None,
                note: None,
            });
        }
    }
    rejections
}

/// Sets aside each type that holds a raw pointer once a set-aside item reaches its
/// representation: a pointer into the island's memory points at nothing translated code has, so
/// the values of such a type stay in the island, and translated code holds them by handles.
pub(super) fn keep_pointing(classification: &Classification, set_aside: &mut BTreeSet<SymbolId>) {
    let reached = |adt: &SymbolId| {
        classification
            .representations
            .get(adt)
            .is_some_and(|owners| {
                owners.keys().any(|owner| match owner {
                    Owner::Item(item) => set_aside.contains(item),
                    Owner::Module(_) => false,
                })
            })
    };
    let kept: Vec<SymbolId> = classification
        .needs
        .iter()
        .filter_map(|item| match item.owner {
            Owner::Item(adt) => item
                .sites
                .iter()
                .any(|site| site.need == Need::RawPointer)
                .then_some(adt),
            Owner::Module(_) => None,
        })
        .filter(|adt| matches!(classification.handles.get(adt), Some(Ok(_))))
        .filter(|adt| !set_aside.contains(adt) && reached(adt))
        .collect();
    set_aside.extend(kept);
}
