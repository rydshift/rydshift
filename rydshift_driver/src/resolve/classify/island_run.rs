//! The crate's own items only an island runs: what translated code meets no bound by, and calls
//! nothing of.

use std::collections::{BTreeMap, BTreeSet};

use rustc_hir::def_id::LocalDefId;
use rydshift_ir::island::classification::refusals::CannotCross;
use rydshift_ir::island::classification::{Candidate, Owner, Reach};
use rydshift_ir::symbol::SymbolId;

use super::crossing::Crosser;
use crate::resolve::Resolver;

impl Resolver<'_> {
    /// Whether only an island runs `symbol`: a linked crate's item that it alone runs or that
    /// could not be translated, or one of this crate's that classification found so.
    pub(super) fn only_an_island_runs(&self, symbol: SymbolId) -> bool {
        self.is_linked_island_only(symbol)
            || self.is_linked_failure(symbol)
            || self.island_run.borrow().contains(&symbol)
    }

    /// Whether there is any item `only_an_island_runs`.
    pub(super) fn has_island_only(&self) -> bool {
        self.links_island_only() || !self.island_run.borrow().is_empty()
    }
}

/// What classification knows of the crate's items where it looks for those only an island runs.
pub(super) struct Known<'known> {
    pub(super) candidates: &'known BTreeMap<SymbolId, Result<Candidate, CannotCross>>,
    /// The candidates that are generic, which may be exports at host proxies.
    pub(super) generic: &'known BTreeMap<SymbolId, LocalDefId>,
    pub(super) reach: &'known BTreeMap<SymbolId, Reach>,
    /// The driver's own code of island values, which stays translated.
    pub(super) anchored: &'known BTreeSet<SymbolId>,
}

/// Finds which of the crate's items only an island runs: each of `needy`, which the back end
/// cannot express, that cannot be an export, and whatever calls one and cannot be either. Gives
/// the generic ones of them as candidates at host proxies.
pub(super) fn find_island_run<'tcx>(
    resolver: &Resolver<'tcx>,
    crosser: &mut Crosser<'_, 'tcx>,
    needy: impl IntoIterator<Item = SymbolId>,
    known: &Known<'_>,
) -> BTreeMap<SymbolId, Result<Candidate, CannotCross>> {
    let mut proxied = BTreeMap::new();
    let mut pending: Vec<SymbolId> = needy.into_iter().collect();
    let mut seen: BTreeSet<SymbolId> = BTreeSet::new();
    while let Some(symbol) = pending.pop() {
        if known.anchored.contains(&symbol) || !seen.insert(symbol) {
            continue;
        }
        let exported = match (known.candidates.get(&symbol), known.generic.get(&symbol)) {
            (Some(Err(CannotCross::Generic)), Some(def)) => proxied
                .entry(symbol)
                .or_insert_with(|| crosser.proxied(symbol, *def))
                .is_ok(),
            (Some(candidate), _) => candidate.is_ok(),
            (None, _) => continue,
        };
        if exported {
            continue;
        }
        resolver.island_run.borrow_mut().insert(symbol);
        if let Some(Reach::Named(owners) | Reach::Public(owners)) = known.reach.get(&symbol) {
            pending.extend(owners.iter().filter_map(|owner| match owner {
                Owner::Item(caller) => Some(*caller),
                Owner::Module(_) => None,
            }));
        }
    }
    proxied
}
