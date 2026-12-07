//! Callers that are exports in place of what they call, which cannot be one: monomorphic callers
//! that let generic code stay inside an island, and what other crates call from theirs.

use std::collections::{BTreeMap, BTreeSet};

use super::super::classification::crossing::{Crossing, Given, Lend};
use super::super::classification::refusals::CannotCross;
use super::super::classification::{Candidate, Classification, Owner, Reach};
use super::Rejection;
use super::choose::crossed;
use super::choose::instantiated_by_crates;
use crate::backend::{Capabilities, IslandHost, IslandSupport};
use crate::symbol::{SymbolId, SymbolTable};

/// Moves every caller of a set-aside item that cannot be an island function into the island
/// when all of its local callers are items. The caller is the export in its place: of generic
/// code, rustc monomorphizes it inside the island, and no generic value crosses its boundary;
/// of anything else, it is called there as Rust calls it, and only what the caller takes and
/// gives crosses. A dependency's public one is reached the same way by the crates that name it
/// (`instantiated`). One whose pointer-sized value is not the same value in the island `host`
/// hosts is no island function either, and its callers stand in for it the same way.
pub(super) fn promote_callers(
    classification: &Classification,
    host: &IslandHost,
    set_aside: &mut BTreeSet<SymbolId>,
) {
    let analysed = classification.session.pointer_width;
    loop {
        let promoted: BTreeSet<SymbolId> = set_aside
            .iter()
            // A generic function the program calls at host proxies is an island function.
            .filter(
                |symbol| match crossed(classification, **symbol, set_aside) {
                    Ok(candidate) => {
                        candidate.pointer_sized.is_some() && host.target.pointer_width != analysed
                    }
                    Err(_) => true,
                },
            )
            .filter_map(|symbol| match classification.reach.get(symbol) {
                Some(Reach::Named(owners) | Reach::Public(owners)) if only_items(owners) => {
                    Some(owners)
                }
                Some(Reach::Named(_) | Reach::Public(_) | Reach::Everywhere) | None => None,
            })
            .flat_map(|owners| owners.iter())
            .filter_map(|owner| match owner {
                Owner::Item(symbol) => Some(*symbol),
                Owner::Module(_) => None,
            })
            .filter(|symbol| {
                !set_aside.contains(symbol) && !classification.anchored.contains(symbol)
            })
            .collect();
        if promoted.is_empty() {
            return;
        }
        set_aside.extend(promoted);
    }
}

/// What calls an island function that lends or gives a slice of values the island keeps, and
/// is not set aside: such a slice is where the island keeps the values, which no row translated
/// code holds is, so each caller is set aside to call the function in the island.
pub(super) fn row_callers(
    classification: &Classification,
    candidates: &BTreeMap<SymbolId, &Candidate>,
    set_aside: &BTreeSet<SymbolId>,
) -> BTreeSet<SymbolId> {
    candidates
        .iter()
        .filter(|(_, candidate)| lends_rows(&candidate.crossing))
        .filter_map(|(symbol, _)| match classification.reach.get(symbol) {
            Some(Reach::Named(owners) | Reach::Public(owners)) => Some(owners),
            Some(Reach::Everywhere) | None => None,
        })
        .flat_map(|owners| owners.iter())
        .filter_map(|owner| match owner {
            Owner::Item(symbol) => Some(*symbol),
            Owner::Module(_) => None,
        })
        .filter(|symbol| !set_aside.contains(symbol))
        .collect()
}

/// Whether what crosses lends or gives a slice of values the island keeps.
fn lends_rows(crossing: &Crossing) -> bool {
    fn gives(given: &Given) -> bool {
        match given {
            Given::ShownElements => true,
            Given::Option(inner) => gives(inner),
            Given::Result(success, failure) => gives(success) || gives(failure),
            Given::ControlFlow(broken, continued) => gives(broken) || gives(continued),
            Given::Tuple(fields) => fields.iter().any(gives),
            Given::Vec(inner) | Given::Box(inner) | Given::Array(inner) => gives(inner),
            Given::Encoded
            | Given::ShownError
            | Given::Handle
            | Given::Shown
            | Given::Proxy { .. } => false,
        }
    }
    match crossing {
        Crossing::Direct { .. } => false,
        Crossing::Bytes { params, output } => {
            params.iter().any(|lend| matches!(lend, Lend::Elements(_))) || gives(output)
        }
    }
}

/// What names a linked crate's function that only an island runs where the build has no
/// islands to instantiate it in. A declaration that is no item of the IR is compiled into the
/// island with everything else, as its needs are.
pub(super) fn island_callers_refused(
    classification: &Classification,
    capabilities: &Capabilities,
    symbols: &SymbolTable,
) -> Vec<Rejection> {
    let name = |symbol: SymbolId| {
        symbols.get(symbol).map_or_else(
            || "a function".to_owned(),
            |item| format!("`{}`", item.name),
        )
    };
    classification
        .island_callers
        .iter()
        .filter_map(|(owner, (function, span))| {
            let (Owner::Item(caller), IslandSupport::OptIn(hint)) = (owner, &capabilities.islands)
            else {
                return None;
            };
            Some(Rejection {
                owner: *owner,
                span: *span,
                module: symbols.get(*caller)?.module,
                message: format!(
                    "rydshift: {} only an island runs, and this build has no islands",
                    name(*function)
                ),
                help: Some(hint.help.clone()),
                note: None,
            })
        })
        .collect()
}

/// Whether every one of `owners` is an item, which can be set aside, rather than a module.
fn only_items(owners: &BTreeSet<Owner>) -> bool {
    owners.iter().all(|owner| matches!(owner, Owner::Item(_)))
}

/// The refused items of a dependency that are public functions every local caller of which is
/// set aside: the crates that link it reach each from their own island, which calls it there
/// and instantiates it where it is generic, so none is an error. Each is taken out of
/// `refused` and given with why it was. The package's public items are named by the program's
/// own code, which reaches into the island only through an export.
pub(super) fn instantiated(
    classification: &Classification,
    refused: &mut BTreeMap<SymbolId, CannotCross>,
    set_aside: &BTreeSet<SymbolId>,
) -> BTreeMap<SymbolId, CannotCross> {
    let (found, kept) = std::mem::take(refused)
        .into_iter()
        .partition(|(symbol, _)| instantiated_by_crates(classification, *symbol, set_aside));
    *refused = kept;
    found
}
