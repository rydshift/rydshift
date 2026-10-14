//! Selection: which items a back end cannot translate, given what it expresses.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use super::classification::{
    Candidate, CannotCross, Classification, Home, ItemNeeds, Owner, Session,
};
use super::manifest::{Injection, IslandBuild, Position};
use super::shim::{exports_module, support_module};
use crate::codegen::traits::{Capabilities, IslandHost, IslandSupport};
use crate::ir::island::{Island, IslandSignature};
use crate::ir::need::{Need, NeedSite};
use crate::ir::symbol::{ModuleId, SpanId, SymbolId, SymbolTable};

/// Something in the crate the back end can neither express nor set aside.
#[derive(PartialEq, Eq, Debug)]
pub struct Rejection {
    pub span: SpanId,
    /// The module that is left out of the crate for it.
    pub module: ModuleId,
    pub message: String,
    pub help: Option<String>,
    /// What else there is to know: how many more places have the same need.
    pub note: Option<String>,
}

#[derive(Default, PartialEq, Eq, Debug)]
pub struct Selection {
    /// The items that are not translated: something in each has no form in the output
    /// language.
    pub set_aside: BTreeSet<SymbolId>,
    /// The items set aside that are reached through an export of an island. Each stands for
    /// itself and for every item written in it.
    pub islands: BTreeMap<SymbolId, Island>,
    /// How the island those are exports of is built, when there are any.
    pub build: Option<IslandBuild>,
    pub rejections: Vec<Rejection>,
}

/// The export an island function is reached through.
fn export_name(symbol: SymbolId) -> String {
    format!("__rydshift_island_{}", symbol.0)
}

/// The signature as it crosses to the island `host` hosts, where a value as wide as a
/// pointer is the same value only when the island's pointers are as wide as the ones the
/// crate was analysed with.
fn crossing(
    candidate: &Candidate,
    host: &IslandHost,
    session: &Session,
) -> Result<IslandSignature, CannotCross> {
    // What every export stands on is written into the crate's root.
    if session.root.is_none() {
        return Err(CannotCross::ModuleWithoutFile);
    }
    let signature = &candidate.signature;
    let analysed = session.pointer_width;
    let island = host.target.pointer_width();
    let widths_differ = island != analysed;
    let pointer_sized = signature
        .params
        .iter()
        .map(|param| param.scalar)
        .chain(signature.output)
        .find(|scalar| widths_differ && scalar.is_pointer_sized());
    match pointer_sized {
        Some(scalar) => Err(CannotCross::Width {
            ty: scalar.rust_name().to_owned(),
            analysed,
            island,
        }),
        None => Ok(signature.clone()),
    }
}

/// The build of the island `islands` are exports of: an export for each beside the function
/// it reaches, and what the exports stand on in the crate's root.
fn build(
    host: &IslandHost,
    classification: &Classification,
    root: &Path,
    islands: &[(&Island, &Home)],
) -> IslandBuild {
    let session = &classification.session;
    let mut modules: BTreeMap<(&PathBuf, Position), Vec<(&Island, &Home)>> = BTreeMap::new();
    for (island, home) in islands {
        modules
            .entry((&home.file, home.position))
            .or_default()
            .push((*island, *home));
    }
    let mut injections: Vec<Injection> = modules
        .into_iter()
        .map(|((file, position), functions)| Injection {
            file: file.clone(),
            position,
            source: exports_module(functions),
        })
        .collect();
    injections.push(Injection {
        file: root.to_path_buf(),
        position: Position::End,
        source: support_module(),
    });
    IslandBuild {
        target: host.target,
        provides: host.provides.clone(),
        overflow_checks: session.overflow_checks,
        debug_assertions: session.debug_assertions,
        exports: islands
            .iter()
            .map(|(island, _)| island.export.clone())
            .collect(),
        injections,
        layouts: classification.layouts.clone(),
    }
}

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

/// An item is set aside for any need the back end does not express, and so is every item
/// whose body it is written in: nothing outside that body can name it, so it is the item
/// around it that stands for it. The outermost such item is reached through an export of an
/// island when the back end has islands and the item's signature can cross to one; otherwise
/// each need in it is reported, once per item, where it first appears.
pub fn select(
    classification: &Classification,
    capabilities: &Capabilities,
    symbols: &SymbolTable,
) -> Selection {
    let mut selection = Selection::default();
    let unexpressed: Vec<(&ItemNeeds, Vec<&NeedSite>)> = classification
        .needs
        .iter()
        .map(|item| {
            let sites: Vec<&NeedSite> = item
                .sites
                .iter()
                .filter(|site| !capabilities.expresses.contains(&site.need))
                .collect();
            (item, sites)
        })
        .filter(|(_, sites)| !sites.is_empty())
        .collect();
    for (item, _) in &unexpressed {
        if let Owner::Item(symbol) = item.owner {
            selection.set_aside.insert(symbol);
        }
    }
    let mut promoted: Vec<SymbolId> = selection.set_aside.iter().copied().collect();
    while let Some(inner) = promoted.pop() {
        if let Some(outer) = classification.enclosing.get(&inner)
            && selection.set_aside.insert(*outer)
        {
            promoted.push(*outer);
        }
    }
    let root_of = |symbol: SymbolId| {
        let mut root = symbol;
        while let Some(outer) = classification.enclosing.get(&root) {
            root = *outer;
        }
        root
    };
    // Why each outermost item cannot be an island, for those that cannot.
    let mut refused: BTreeMap<SymbolId, CannotCross> = BTreeMap::new();
    if let IslandSupport::Enabled(host) = &capabilities.islands {
        let roots: BTreeSet<SymbolId> = selection
            .set_aside
            .iter()
            .map(|symbol| root_of(*symbol))
            .collect();
        let mut homes: BTreeMap<SymbolId, &Home> = BTreeMap::new();
        for root in roots {
            let crossed = match classification.candidates.get(&root) {
                Some(Ok(candidate)) => crossing(candidate, host, &classification.session)
                    .map(|signature| (signature, &candidate.home)),
                Some(Err(reason)) => Err(reason.clone()),
                None => Err(CannotCross::NotAFunction),
            };
            match crossed {
                Ok((signature, home)) => {
                    homes.insert(root, home);
                    selection.islands.insert(
                        root,
                        Island {
                            export: export_name(root),
                            signature,
                        },
                    );
                }
                Err(reason) => {
                    refused.insert(root, reason);
                }
            }
        }
        let exported: Vec<(&Island, &Home)> = selection
            .islands
            .iter()
            .filter_map(|(symbol, island)| Some((island, *homes.get(symbol)?)))
            .collect();
        if let (Some(root), false) = (&classification.session.root, exported.is_empty()) {
            selection.build = Some(build(host, classification, root, &exported));
        }
    }
    for (item, sites) in &unexpressed {
        // What a need is reported as, or `None` when the item is reached through an island.
        let report = |need: Need| -> Option<(String, Option<String>)> {
            match (&capabilities.islands, item.owner) {
                (IslandSupport::OptIn(hint), _) => {
                    Some(((hint.error)(need), Some(hint.help.to_owned())))
                }
                // A declaration that is not an item of the IR is compiled into the island with
                // everything else, and needs no export of its own.
                (IslandSupport::Enabled(_), Owner::Module(_)) => None,
                (IslandSupport::Enabled(_), Owner::Item(symbol)) => {
                    let root = root_of(symbol);
                    let reason = refused.get(&root)?;
                    let name = symbols
                        .get(root)
                        .map_or("this item", |symbol| symbol.name.as_str());
                    Some((
                        format!(
                            "rydshift: {} need an island, and `{name}` cannot be one: {reason}",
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
            selection.rejections.push(Rejection {
                span: site.span,
                module: item.module,
                message,
                help,
                note: unshown(others, item.owner),
            });
        }
    }
    selection
}

#[cfg(test)]
mod tests;
