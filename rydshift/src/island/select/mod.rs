//! Selection: which items a back end cannot translate, given what it expresses.

mod build;
mod kept;

use std::collections::{BTreeMap, BTreeSet};

use super::classification::{
    Candidate, CannotCross, Classification, ItemNeeds, Owner, Reach, Session,
};
use super::manifest::{IslandBuild, crate_key, export_name};
use crate::codegen::traits::{Capabilities, IslandHost, IslandSupport};
use crate::ir::island::Convention;
use crate::ir::need::{Need, NeedSite};
use crate::ir::symbol::{ModuleId, SpanId, SymbolId, SymbolTable};
use build::build;
use kept::{internal_methods, representation_rejections, visible_types};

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
    /// The types whose values stay in the island, translated code holding each by a handle,
    /// and the export that drops a value of each when some island function gives one.
    pub opaque: BTreeMap<SymbolId, Option<String>>,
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

/// The export that drops a value of the type `symbol` whose values stay in the island.
fn release_export(session: &Session, symbol: SymbolId) -> String {
    export_name(
        &crate_key(session.unit, &session.crate_name),
        &format!("drop:{}", symbol.0),
    )
}

/// What keeps `candidate` from crossing to the island `host` hosts, if anything: a value as
/// wide as a pointer is the same value only when the island's pointers are as wide as the
/// ones the crate was analysed with, and a value that stays in the island is one of a type
/// the island keeps every value of.
fn refusal(
    candidate: &Candidate,
    host: &IslandHost,
    classification: &Classification,
    opaque: &BTreeSet<SymbolId>,
) -> Option<CannotCross> {
    let session = &classification.session;
    // What every export stands on is written into the crate's root.
    if session.root.is_none() {
        return Some(CannotCross::ModuleWithoutFile);
    }
    if let Some(translated) = candidate
        .handles
        .iter()
        .find(|handle| !opaque.contains(handle))
    {
        let name = match classification.handles.get(translated) {
            Some(Ok(handle)) => handle.name.clone(),
            Some(Err(_)) | None => format!("the type {}", translated.0),
        };
        return Some(CannotCross::Translated { name });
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

/// The island functions chosen among the outermost items set aside, and why each of the rest
/// cannot be one.
struct Chosen<'classification> {
    islands: BTreeMap<SymbolId, Export>,
    candidates: BTreeMap<SymbolId, &'classification Candidate>,
    refused: BTreeMap<SymbolId, CannotCross>,
}

impl Chosen<'_> {
    /// The types whose values the island functions give translated code, or take from it.
    fn given(&self) -> BTreeSet<SymbolId> {
        self.candidates
            .values()
            .flat_map(|candidate| candidate.handles.iter().copied())
            .collect()
    }

    /// Keeps only what translated code reaches, with `set_aside` set aside: what nothing
    /// translated reaches is compiled into the island with whatever names it, needs no export,
    /// and whether it could have crossed is no matter.
    fn reached(mut self, classification: &Classification, set_aside: &BTreeSet<SymbolId>) -> Self {
        let mut island = set_aside.clone();
        follow(classification, &mut island);
        let reached = |root: &SymbolId| is_reached(*root, classification, &island);
        self.islands.retain(|root, _| reached(root));
        self.candidates.retain(|root, _| reached(root));
        self.refused.retain(|root, _| reached(root));
        self
    }
}

/// Which of `roots` are island functions, given that the values of `opaque` stay in the
/// island.
fn choose<'classification>(
    classification: &'classification Classification,
    host: &IslandHost,
    roots: &BTreeSet<SymbolId>,
    opaque: &BTreeSet<SymbolId>,
) -> Chosen<'classification> {
    let mut chosen = Chosen {
        islands: BTreeMap::new(),
        candidates: BTreeMap::new(),
        refused: BTreeMap::new(),
    };
    for root in roots {
        let crossed = match classification.candidates.get(root) {
            Some(Ok(candidate)) => match refusal(candidate, host, classification, opaque) {
                Some(reason) => Err(reason),
                None => Ok(candidate),
            },
            Some(Err(reason)) => Err(reason.clone()),
            None => Err(CannotCross::NotAFunction),
        };
        match crossed {
            Ok(candidate) => {
                chosen.candidates.insert(*root, candidate);
                chosen.islands.insert(
                    *root,
                    Export {
                        symbol: *root,
                        name: island_export(&classification.session, *root),
                        convention: candidate.crossing.convention(),
                        params: candidate.names.clone(),
                    },
                );
            }
            Err(reason) => {
                chosen.refused.insert(*root, reason);
            }
        }
    }
    chosen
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
    // A type that is set aside keeps its values in the island when there is one, and
    // translated code holds them by handles: whatever reaches the representation of one is
    // set aside with it.
    let opaque: BTreeSet<SymbolId> = match &capabilities.islands {
        IslandSupport::Enabled(_) => selection
            .set_aside
            .iter()
            .filter(|symbol| classification.handles.contains_key(symbol))
            .copied()
            .collect(),
        IslandSupport::OptIn(_) => BTreeSet::new(),
    };
    for owner in opaque
        .iter()
        .filter_map(|adt| classification.representations.get(adt))
        .flat_map(BTreeMap::keys)
    {
        if let Owner::Item(symbol) = owner {
            selection.set_aside.insert(*symbol);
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
        // Translated code sees a type that stays in the island when something translated has
        // a value of it or an island function gives one: until then, the methods of its
        // traits' impls are the island's alone.
        let mut visible = visible_types(classification, &opaque, &selection.set_aside);
        let (set_aside, chosen) = loop {
            let internal = internal_methods(classification, &opaque, &visible);
            let mut set_aside = selection.set_aside.clone();
            set_aside.extend(&internal);
            // A type that keeps its values in the island is no function to export; one
            // declared in a function goes with it.
            let roots: BTreeSet<SymbolId> = set_aside
                .iter()
                .map(|symbol| root_of(*symbol))
                .filter(|root| !opaque.contains(root) && !internal.contains(root))
                .collect();
            let chosen =
                choose(classification, host, &roots, &opaque).reached(classification, &set_aside);
            let given = chosen.given();
            if given.is_subset(&visible) {
                break (set_aside, chosen);
            }
            visible.extend(given);
        };
        selection.set_aside = set_aside;
        let given = chosen.given();
        selection.islands = chosen.islands;
        refused = chosen.refused;
        let exported: Vec<(&Export, &Candidate)> = selection
            .islands
            .iter()
            .filter_map(|(symbol, export)| Some((export, *chosen.candidates.get(symbol)?)))
            .collect();
        // A value of a type that stays in the island reaches translated code only through an
        // island function, and is dropped through the island when one does.
        selection.opaque = opaque
            .iter()
            .map(|adt| {
                let export = given
                    .contains(adt)
                    .then(|| release_export(&classification.session, *adt));
                (*adt, export)
            })
            .collect();
        follow(classification, &mut selection.set_aside);
        selection
            .rejections
            .extend(shared_state(classification, &selection.set_aside, symbols));
        if let (Some(root), false) = (&classification.session.root, exported.is_empty()) {
            selection.build = Some(build(
                host,
                classification,
                root,
                &exported,
                &selection.opaque,
            ));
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
    // An item set aside only for what it does with a type that stays in the island has no
    // need of its own to report.
    let reported: BTreeSet<SymbolId> = unexpressed
        .iter()
        .filter_map(|(item, _)| match item.owner {
            Owner::Item(symbol) => Some(root_of(symbol)),
            Owner::Module(_) => None,
        })
        .collect();
    selection.rejections.extend(representation_rejections(
        classification,
        &opaque,
        &refused,
        &reported,
        root_of,
        symbols,
    ));
    selection
}

#[cfg(test)]
mod tests;
