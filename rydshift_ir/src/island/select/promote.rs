//! Monomorphic callers that let generic code stay inside an island.

use std::collections::BTreeSet;

use super::super::classification::{CannotCross, Classification, Owner, Reach};
use crate::symbol::SymbolId;

/// Moves every caller of a generic set-aside function into the island when all of its callers
/// are local items. The caller is the export, so rustc monomorphizes the generic function inside
/// the island and no generic values cross its boundary.
pub(super) fn promote_generic_callers(
    classification: &Classification,
    set_aside: &mut BTreeSet<SymbolId>,
) {
    loop {
        let promoted: BTreeSet<SymbolId> = set_aside
            .iter()
            .filter(|symbol| {
                matches!(
                    classification.candidates.get(symbol),
                    Some(Err(CannotCross::Generic))
                )
            })
            .filter_map(|symbol| match classification.reach.get(symbol) {
                Some(Reach::Named(owners))
                    if owners.iter().all(|owner| matches!(owner, Owner::Item(_))) =>
                {
                    Some(owners)
                }
                Some(Reach::Named(_) | Reach::Everywhere) | None => None,
            })
            .flat_map(|owners| owners.iter())
            .filter_map(|owner| match owner {
                Owner::Item(symbol) => Some(*symbol),
                Owner::Module(_) => None,
            })
            .filter(|symbol| !set_aside.contains(symbol))
            .collect();
        if promoted.is_empty() {
            return;
        }
        set_aside.extend(promoted);
    }
}
