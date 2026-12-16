//! What is reported of what selection could neither translate nor reach through an island:
//! each need once per item, each item set aside by name, and what reaches into a value that
//! stays in the island.

use std::collections::{BTreeMap, BTreeSet};

use super::super::classification::refusals::CannotCross;
use super::super::classification::{Audience, Classification, ItemNeeds, Owner, Reach};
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

/// Why each outermost item that translated code reaches cannot be an island function, which of
/// those another error explains already, and what the island compiles.
pub(super) struct Refused<'s> {
    pub reasons: &'s BTreeMap<SymbolId, CannotCross>,
    pub explained: &'s BTreeSet<SymbolId>,
    pub island: &'s BTreeSet<SymbolId>,
}

/// What translated code reaches `root` from, which `island` does not compile: an item that
/// names it, or calls generic code with a bound its impl answers, a module, or another crate.
fn reached_from(
    classification: &Classification,
    symbols: &SymbolTable,
    island: &BTreeSet<SymbolId>,
    root: SymbolId,
) -> Option<String> {
    let (owners, public) = match classification.reach.get(&root)? {
        Reach::Named(owners) => (owners, false),
        Reach::Public(owners) => (owners, true),
        Reach::Everywhere => return None,
    };
    let translated = owners.iter().find(|owner| match owner {
        Owner::Item(item) => !island.contains(item),
        Owner::Module(_) => true,
    });
    match translated {
        Some(Owner::Item(item)) => Some(symbols.get(*item).map_or_else(
            || "translated code reaches it".to_owned(),
            |symbol| format!("`{}` reaches it, and is translated", symbol.name),
        )),
        Some(Owner::Module(_)) => {
            Some("a module reaches it outside any item, and is translated".to_owned())
        }
        None => public.then(|| match classification.session.audience {
            Audience::Program => "the package's program reaches it as a public item, at what \
                                   no code of the crate instantiates it at"
                .to_owned(),
            Audience::Crates => "another crate reaches it as a public item of this one, and \
                                  instantiates nothing in this crate's island"
                .to_owned(),
        }),
    }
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
        // Reaching memory through a raw pointer needs the pointer: an item that does is reported
        // for that alone.
        let reaches_memory = sites.iter().any(|site| site.need == Need::PointerMemory);
        let mut reported: Vec<Need> = Vec::new();
        for site in sites {
            if reported.contains(&site.need) || (reaches_memory && site.need == Need::RawPointer) {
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
                note: reached_from(classification, symbols, refused.island, *root),
            });
        }
    }
    rejections
}
