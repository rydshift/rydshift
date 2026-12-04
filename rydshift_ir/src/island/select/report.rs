//! What is reported of what selection could neither translate nor reach through an island:
//! each need once per item, each item set aside by name, and what reaches into a value that
//! stays in the island.

use std::collections::{BTreeMap, BTreeSet};

use super::super::classification::refusals::CannotCross;
use super::super::classification::{Classification, ItemNeeds, Owner};
use super::Rejection;
use super::kept::representation_rejections;
use crate::backend::{Capabilities, IslandSupport};
use crate::need::{Need, NeedSite};
use crate::symbol::{SymbolId, SymbolTable};

/// That `others` more places in `owner` have a need already reported there once.
fn unshown(others: usize, owner: Owner) -> Option<String> {
    let place = match owner {
        Owner::Item(_) => "item",
        Owner::Module(_) => "module",
    };
    match others {
        0 => None,
        1 => Some(format!("1 more use in this {place} is not shown")),
        _ => Some(format!("{others} more uses in this {place} are not shown")),
    }
}

/// Why each outermost item that translated code reaches cannot be an island function, and which
/// of those another error explains already.
pub(super) struct Refused<'s> {
    pub reasons: &'s BTreeMap<SymbolId, CannotCross>,
    pub explained: &'s BTreeSet<SymbolId>,
}

/// Every error of what was set aside and could not be reached through an island.
pub(super) fn reported(
    classification: &Classification,
    capabilities: &Capabilities,
    symbols: &SymbolTable,
    unexpressed: &[(&ItemNeeds, Vec<&NeedSite>)],
    refused: &Refused<'_>,
    opaque: &BTreeSet<SymbolId>,
    root_of: impl Fn(SymbolId) -> SymbolId,
) -> Vec<Rejection> {
    let mut rejections = Vec::new();
    for (item, sites) in unexpressed {
        // What a need is reported as, or `None` when the item is reached through an island.
        let report = |need: Need| -> Option<(String, Option<String>)> {
            match (&capabilities.islands, item.owner) {
                (IslandSupport::OptIn(hint), _) => {
                    Some((hint.error(need), Some(hint.help.clone())))
                }
                // A declaration that is not an item of the IR is compiled into the island with
                // everything else, and needs no export of its own.
                (IslandSupport::Enabled(_), Owner::Module(_)) => None,
                (IslandSupport::Enabled(_), Owner::Item(symbol)) => {
                    let root = root_of(symbol);
                    let reason = refused.reasons.get(&root)?;
                    let name = symbols.get(root).map_or_else(
                        || "this item".to_owned(),
                        |symbol| format!("`{}`", symbol.name),
                    );
                    Some((
                        format!(
                            "rydshift: {} need an island, and {name} cannot be one: {reason}",
                            need.plural()
                        ),
                        None,
                    ))
                }
            }
        };
        let mut reported: Vec<Need> = Vec::new();
        for site in sites {
            if reported.contains(&site.need) {
                continue;
            }
            reported.push(site.need);
            let Some((message, help)) = report(site.need) else {
                continue;
            };
            let others = sites
                .iter()
                .filter(|other| other.need == site.need)
                .count()
                .saturating_sub(1);
            rejections.push(Rejection {
                owner: item.owner,
                span: site.span,
                module: item.module,
                message,
                help,
                note: unshown(others, item.owner),
            });
        }
    }
    // An item set aside by name, or only for what it does with a type that stays in the
    // island, has no need of its own to report.
    let mut reported: BTreeSet<SymbolId> = unexpressed
        .iter()
        .filter_map(|(item, _)| match item.owner {
            Owner::Item(symbol) => Some(root_of(symbol)),
            Owner::Module(_) => None,
        })
        .collect();
    for root in classification.forced.iter().map(|symbol| root_of(*symbol)) {
        let (Some(reason), Some(item)) = (refused.reasons.get(&root), symbols.get(root)) else {
            continue;
        };
        if reported.insert(root) {
            rejections.push(Rejection {
                owner: Owner::Item(root),
                span: item.span,
                module: item.module,
                message: format!(
                    "rydshift: `[island]` sets `{}` aside, and it cannot be an island function: {reason}",
                    item.name
                ),
                help: None,
                note: None,
            });
        }
    }
    let representations = representation_rejections(
        classification,
        opaque,
        refused.reasons,
        &reported,
        &root_of,
        symbols,
    );
    reported.extend(
        representations
            .iter()
            .filter_map(|rejection| match rejection.owner {
                Owner::Item(symbol) => Some(symbol),
                Owner::Module(_) => None,
            }),
    );
    rejections.extend(representations);
    // Anything else translated code reaches is set aside with what it calls or names that needs
    // an island, and has no need of its own: that it cannot be an island function is its error.
    for (root, reason) in refused.reasons {
        let Some(item) = symbols.get(*root) else {
            continue;
        };
        if !refused.explained.contains(root) && reported.insert(*root) {
            rejections.push(Rejection {
                owner: Owner::Item(*root),
                span: item.span,
                module: item.module,
                message: format!(
                    "rydshift: `{}` is set aside with what it calls, which needs an island, and it cannot be an island function: {reason}",
                    item.name
                ),
                help: None,
                note: None,
            });
        }
    }
    rejections
}
