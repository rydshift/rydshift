//! Selection: which items a back end cannot translate, given what it expresses.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use super::classification::{
    Candidate, CannotCross, Classification, ItemNeeds, Owner, Place, Reach, Record, Session,
};
use super::manifest::{Injection, IslandBuild, Position, crate_key, export_name};
use super::shim::{Exported, entries_module, exports_module, support_module, wire_module};
use crate::codegen::traits::{Capabilities, IslandHost, IslandSupport};
use crate::ir::island::Convention;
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
    pub islands: BTreeMap<SymbolId, Export>,
    /// How the island those are exports of is built, when there are any.
    pub build: Option<IslandBuild>,
    pub rejections: Vec<Rejection>,
}

/// An island function as selection leaves it: the export it is reached through, how its
/// values cross, and the name each parameter was given.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Export {
    /// The island function it reaches.
    pub symbol: SymbolId,
    pub name: String,
    pub convention: Convention,
    pub params: Vec<String>,
}

/// The export an island function is reached through.
fn island_export(session: &Session, symbol: SymbolId) -> String {
    export_name(
        &crate_key(session.unit, &session.crate_name),
        &format!("island:{}", symbol.0),
    )
}

/// What keeps `candidate` from crossing to the island `host` hosts, if anything: a value as
/// wide as a pointer is the same value only when the island's pointers are as wide as the
/// ones the crate was analysed with.
fn refusal(candidate: &Candidate, host: &IslandHost, session: &Session) -> Option<CannotCross> {
    // What every export stands on is written into the crate's root.
    if session.root.is_none() {
        return Some(CannotCross::ModuleWithoutFile);
    }
    let analysed = session.pointer_width;
    let island = host.target.pointer_width();
    candidate
        .pointer_sized
        .as_ref()
        .filter(|_| island != analysed)
        .map(|ty| CannotCross::Width {
            ty: ty.clone(),
            analysed,
            island,
        })
}

/// Whether anything that is translated can reach the set-aside item `symbol`: code outside
/// the crate, or an item that names it and is not itself set aside.
fn is_reached(
    symbol: SymbolId,
    classification: &Classification,
    set_aside: &BTreeSet<SymbolId>,
) -> bool {
    match classification.reach.get(&symbol) {
        Some(Reach::Named(named)) => named.iter().any(|by| match by {
            Owner::Item(item) => !set_aside.contains(item),
            Owner::Module(_) => true,
        }),
        Some(Reach::Everywhere) | None => true,
    }
}

/// Sets aside, with what is set aside already, every item that only set-aside items name:
/// whatever only island code needs is compiled into the island and nowhere else, so code
/// that only an island uses is never translated, whatever it does.
fn follow(classification: &Classification, set_aside: &mut BTreeSet<SymbolId>) {
    loop {
        let followers: Vec<SymbolId> = classification
            .reach
            .iter()
            .filter(|(symbol, _)| !set_aside.contains(symbol))
            .filter(|(symbol, reach)| match reach {
                Reach::Named(named) => {
                    let by_island = |by: &Owner| {
                        matches!(by, Owner::Item(item) if set_aside.contains(item) || item == *symbol)
                    };
                    named.iter().all(by_island)
                        && named.iter().any(|by| matches!(by, Owner::Item(item) if set_aside.contains(item)))
                }
                Reach::Everywhere => false,
            })
            .map(|(symbol, _)| *symbol)
            .collect();
        if followers.is_empty() {
            return;
        }
        set_aside.extend(followers);
    }
}

/// A static that holds state, and that both set-aside items and translated code name: each
/// side would hold a copy of its own, where the program has one.
fn shared_state(
    classification: &Classification,
    set_aside: &BTreeSet<SymbolId>,
    symbols: &SymbolTable,
) -> Vec<Rejection> {
    classification
        .stateful
        .iter()
        .filter(|(static_item, named)| {
            let in_island = named
                .iter()
                .any(|by| matches!(by, Owner::Item(item) if set_aside.contains(item)));
            let translated = !set_aside.contains(static_item)
                || named.iter().any(|by| match by {
                    Owner::Item(item) => !set_aside.contains(item),
                    Owner::Module(_) => true,
                });
            in_island && translated
        })
        .filter_map(|(static_item, _)| {
            let symbol = symbols.get(*static_item)?;
            Some(Rejection {
                span: symbol.span,
                module: symbol.module,
                message: format!(
                    "rydshift: the static `{}` holds state, and both island code and translated code reach it: each would hold a copy of its own",
                    symbol.name
                ),
                help: None,
                note: None,
            })
        })
        .collect()
}

/// What is written into one module.
#[derive(Default)]
struct Written<'selection> {
    functions: Vec<Exported<'selection>>,
    records: Vec<&'selection Record>,
}

/// The build of the island `islands` are exports of: an export for each beside the function
/// it reaches, the codec of each struct and enum that crosses beside its type, and what
/// those stand on in the crate's root.
fn build(
    host: &IslandHost,
    classification: &Classification,
    root: &Path,
    islands: &[(&Export, &Candidate)],
) -> IslandBuild {
    let session = &classification.session;
    let mut modules: BTreeMap<&Place, Written<'_>> = BTreeMap::new();
    let mut crossing: BTreeSet<SymbolId> = BTreeSet::new();
    for (export, candidate) in islands {
        modules
            .entry(&candidate.home.place)
            .or_default()
            .functions
            .push(Exported {
                export: &export.name,
                function: format!("island_{}", export.symbol.0),
                crossing: &candidate.crossing,
                home: &candidate.home,
            });
        crossing.extend(&candidate.records);
    }
    for record in crossing
        .iter()
        .filter_map(|symbol| classification.records.get(symbol))
    {
        modules
            .entry(&record.place)
            .or_default()
            .records
            .push(record);
    }
    let mut injections: Vec<Injection> = modules
        .into_iter()
        .map(|(place, written)| Injection {
            file: place.file.clone(),
            position: place.position,
            source: exports_module(&written.functions, &written.records),
        })
        .collect();
    let key = crate_key(session.unit, &session.crate_name);
    for source in [support_module(), wire_module(), entries_module(&key)] {
        injections.push(Injection {
            file: root.to_path_buf(),
            position: Position::End,
            source,
        });
    }
    IslandBuild {
        target: host.target,
        provides: host.provides.clone(),
        overflow_checks: session.overflow_checks,
        debug_assertions: session.debug_assertions,
        exports: islands
            .iter()
            .map(|(export, _)| export.name.clone())
            .collect(),
        root: root.to_path_buf(),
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
        let mut chosen: BTreeMap<SymbolId, &Candidate> = BTreeMap::new();
        for root in roots {
            let crossed = match classification.candidates.get(&root) {
                Some(Ok(candidate)) => match refusal(candidate, host, &classification.session) {
                    Some(reason) => Err(reason),
                    None => Ok(candidate),
                },
                Some(Err(reason)) => Err(reason.clone()),
                None => Err(CannotCross::NotAFunction),
            };
            match crossed {
                Ok(candidate) => {
                    chosen.insert(root, candidate);
                    selection.islands.insert(
                        root,
                        Export {
                            symbol: root,
                            name: island_export(&classification.session, root),
                            convention: candidate.crossing.convention(),
                            params: candidate.names.clone(),
                        },
                    );
                }
                Err(reason) => {
                    refused.insert(root, reason);
                }
            }
        }
        // What nothing translated reaches needs no export: it is compiled into the island
        // with whatever names it, and whether it could have crossed is no matter.
        refused.retain(|root, _| is_reached(*root, classification, &selection.set_aside));
        let exported: Vec<(&Export, &Candidate)> = selection
            .islands
            .iter()
            .filter_map(|(symbol, export)| Some((export, *chosen.get(symbol)?)))
            .collect();
        follow(classification, &mut selection.set_aside);
        selection
            .rejections
            .extend(shared_state(classification, &selection.set_aside, symbols));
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
