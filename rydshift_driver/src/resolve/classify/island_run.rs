//! The crate's own items only an island runs: what translated code meets no bound by, and calls
//! nothing of.

use std::collections::{BTreeMap, BTreeSet};

use rustc_hir::def_id::LocalDefId;
use rydshift_ir::island::classification::refusals::CannotCross;
use rydshift_ir::island::classification::{Audience, Candidate, Instantiated, Owner, Reach};
use rydshift_ir::symbol::SymbolId;

use super::crossing::Crosser;
use super::crossing::proxies::values::is_values_module;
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

/// What generic functions are as exports: at host proxies, and at each instance the crate makes of
/// one.
#[derive(Default)]
pub(super) struct Generics {
    pub(super) proxied: BTreeMap<SymbolId, Result<Candidate, CannotCross>>,
    pub(super) instances: BTreeMap<SymbolId, Vec<Instantiated>>,
}

impl Generics {
    /// Finds what the generic function `def` is, where it is not found yet, and whether it can be
    /// an export.
    pub(super) fn find<'tcx>(
        &mut self,
        resolver: &Resolver<'tcx>,
        crosser: &mut Crosser<'_, 'tcx>,
        symbol: SymbolId,
        def: LocalDefId,
    ) -> bool {
        let proxied = self
            .proxied
            .entry(symbol)
            .or_insert_with(|| crosser.proxied(symbol, def))
            .is_ok();
        // The instances the package's code makes are the export where its program can call it at
        // no other, even where proxies could stand in (`select/choose.rs`); but the code the driver
        // writes for island values names the proxies of its own functions.
        let tcx = resolver.tcx;
        let written = tcx
            .opt_local_parent(def)
            .is_some_and(|parent| is_values_module(tcx, parent));
        if proxied && (written || resolver.audience() == Audience::Crates) {
            return true;
        }
        let instanced = self
            .instances
            .entry(symbol)
            .or_insert_with(|| crosser.instances(def))
            .iter()
            .all(|instance| instance.candidate.is_ok());
        proxied || instanced
    }
}

/// Finds which of the crate's items only an island runs: each of `needy`, which the back end
/// cannot express, that cannot be an export, and whatever calls one and cannot be either. Gives
/// what the generic ones of them are as exports.
pub(super) fn find_island_run<'tcx>(
    resolver: &Resolver<'tcx>,
    crosser: &mut Crosser<'_, 'tcx>,
    needy: impl IntoIterator<Item = SymbolId>,
    known: &Known<'_>,
) -> Generics {
    let mut generics = Generics::default();
    let mut pending: Vec<SymbolId> = needy.into_iter().collect();
    let mut seen: BTreeSet<SymbolId> = BTreeSet::new();
    while let Some(symbol) = pending.pop() {
        if known.anchored.contains(&symbol) || !seen.insert(symbol) {
            continue;
        }
        let exported = match (known.candidates.get(&symbol), known.generic.get(&symbol)) {
            (Some(Err(CannotCross::Generic)), Some(def)) => {
                generics.find(resolver, crosser, symbol, *def)
            }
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
    generics
}
