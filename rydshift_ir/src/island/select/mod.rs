//! Selection: which items a back end cannot translate, given what it expresses.

mod build;
mod kept;
mod promote;
mod report;
mod shared;

use std::collections::{BTreeMap, BTreeSet};

use super::classification::{
    Candidate, CannotCross, Classification, HandleHosting, Hosting, ItemNeeds, Owner, Reach,
    Session,
};
use super::manifest::{IslandBuild, crate_key, export_name};
use crate::adt::Opaque;
use crate::backend::{Capabilities, IslandHost, IslandSupport};
use crate::island::home::Convention;
use crate::need::NeedSite;
use crate::symbol::{ModuleId, SpanId, SymbolId, SymbolTable};
use build::build;
use kept::{internal_methods, visible_types};
use promote::promote_generic_callers;
use report::{Refused, reported};
use shared::{share_state, shared_state};

/// Something in the crate the back end can neither express nor set aside.
#[derive(PartialEq, Eq, Debug)]
pub struct Rejection {
    /// The item rejected, or the module a need of no item of the IR is in.
    pub owner: Owner,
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
    /// and the exports that drop and copy a value of each when some island function gives one.
    pub opaque: BTreeMap<SymbolId, Opaque>,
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
        &format!("island:{}", symbol.index),
    )
}

/// The export that drops a value of the type `symbol` whose values stay in the island.
fn release_export(session: &Session, symbol: SymbolId) -> String {
    export_name(
        &crate_key(session.unit, &session.crate_name),
        &format!("drop:{}", symbol.index),
    )
}

/// The export that copies a value of the type `symbol`, which is `Copy`.
fn copy_export(session: &Session, symbol: SymbolId) -> String {
    export_name(
        &crate_key(session.unit, &session.crate_name),
        &format!("copy:{}", symbol.index),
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
            Some(Err(_)) | None => format!("the type {}", translated.index),
        };
        return Some(CannotCross::Translated { name });
    }
    let analysed = session.pointer_width;
    let island = host.target.pointer_width;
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

/// Sets aside, with what is set aside already, every item that only set-aside items name, and
/// every item written in the body of one: whatever only island code needs is compiled into the
/// island and nowhere else, so code that only an island uses is never translated, whatever it
/// does.
fn follow(classification: &Classification, set_aside: &mut BTreeSet<SymbolId>) {
    loop {
        let named = classification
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
            .map(|(symbol, _)| *symbol);
        // Nothing outside an item's body can name what is written in it.
        let written_in = classification
            .enclosing
            .iter()
            .filter(|(inner, outer)| !set_aside.contains(inner) && set_aside.contains(outer))
            .map(|(inner, _)| *inner);
        let followers: Vec<SymbolId> = named.chain(written_in).collect();
        if followers.is_empty() {
            return;
        }
        set_aside.extend(followers);
    }
}

/// Island code that calls the platform. An island is Rust compiled by rustc, which no
/// platform's bindings reach: a binding there would run what it runs in a native build, where
/// there is no platform either.
fn platform_calls(
    classification: &Classification,
    set_aside: &BTreeSet<SymbolId>,
    symbols: &SymbolTable,
) -> Vec<Rejection> {
    classification
        .platform
        .iter()
        .filter(|(item, _)| set_aside.contains(item))
        .filter_map(|(item, call)| {
            let symbol = symbols.get(*item)?;
            Some(Rejection {
                owner: Owner::Item(*item),
                span: call.span,
                module: symbol.module,
                message: format!(
                    "rydshift: `{}` is compiled into the island, which no platform's bindings reach, and it calls `{}`",
                    symbol.name, call.binding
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
    // What the configuration sets aside by name is set aside whatever it needs, where the
    // back end has islands; where it has none, there is nowhere to set it.
    match &capabilities.islands {
        IslandSupport::Enabled(_) => selection
            .set_aside
            .extend(classification.forced.iter().copied()),
        IslandSupport::OptIn(hint) => {
            selection.rejections.extend(
                classification
                    .forced
                    .iter()
                    .filter_map(|symbol| Some((*symbol, symbols.get(*symbol)?)))
                    .map(|(forced, symbol)| Rejection {
                        owner: Owner::Item(forced),
                        span: symbol.span,
                        module: symbol.module,
                        message: format!(
                            "rydshift: `[island]` sets `{}` aside, and this build has no islands",
                            symbol.name
                        ),
                        help: Some(hint.help.clone()),
                        note: None,
                    }),
            );
        }
    }
    if matches!(capabilities.islands, IslandSupport::Enabled(_)) {
        promote_generic_callers(classification, &mut selection.set_aside);
    }
    // A type that is set aside keeps its values in the island when there is one, and
    // translated code holds them by handles: whatever reaches the representation of one is
    // set aside with it. A static that holds state, once island code names it, takes what
    // names it to the island, and that may reach the representation of another such type.
    let mut opaque: BTreeSet<SymbolId> = BTreeSet::new();
    if matches!(capabilities.islands, IslandSupport::Enabled(_)) {
        loop {
            let before = selection.set_aside.len();
            share_state(classification, &mut selection.set_aside);
            opaque = classification
                .handles
                .iter()
                .filter(|(symbol, handle)| {
                    selection.set_aside.contains(symbol)
                        || matches!(
                            handle,
                            Ok(handle)
                                if matches!(&handle.hosting, HandleHosting::Dependency { .. })
                        )
                })
                .map(|(symbol, _)| *symbol)
                .collect();
            for owner in opaque
                .iter()
                .filter(|adt| {
                    matches!(
                        classification.handles.get(adt),
                        Some(Ok(handle)) if matches!(&handle.hosting, HandleHosting::Local { .. })
                    )
                })
                .filter_map(|adt| classification.representations.get(adt))
                .flat_map(BTreeMap::keys)
            {
                if let Owner::Item(symbol) = owner {
                    selection.set_aside.insert(*symbol);
                }
            }
            if selection.set_aside.len() == before {
                break;
            }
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
    // The refused items another rejection already says why of.
    let mut explained: BTreeSet<SymbolId> = BTreeSet::new();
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
        // island function, and is dropped, and copied where it is `Copy`, through the island
        // when one does.
        selection.opaque = opaque
            .iter()
            .map(|adt| {
                let exports = match classification.handles.get(adt) {
                    Some(Ok(handle)) => match &handle.hosting {
                        HandleHosting::Local { .. } if given.contains(adt) => Opaque {
                            drop: Some(release_export(&classification.session, *adt)),
                            copy: handle
                                .copied
                                .then(|| copy_export(&classification.session, *adt)),
                        },
                        HandleHosting::Local { .. } => Opaque {
                            drop: None,
                            copy: None,
                        },
                        HandleHosting::Dependency { release, copy } => Opaque {
                            drop: release.clone(),
                            copy: copy.clone(),
                        },
                    },
                    Some(Err(_)) | None => Opaque {
                        drop: None,
                        copy: None,
                    },
                };
                (*adt, exports)
            })
            .collect();
        follow(classification, &mut selection.set_aside);
        let (shared, sharing) = shared_state(
            classification,
            &selection.set_aside,
            &refused,
            root_of,
            symbols,
        );
        selection.rejections.extend(shared);
        explained.extend(sharing);
        selection.rejections.extend(platform_calls(
            classification,
            &selection.set_aside,
            symbols,
        ));
        // A crate that links a dependency with island functions has an island to hold them,
        // even with none of its own.
        let hosting = classification.session.hosts == Hosting::Dependencies;
        if let (Some(root), true) = (
            &classification.session.root,
            hosting || !exported.is_empty(),
        ) {
            selection.build = Some(build(
                host,
                classification,
                root,
                &exported,
                &selection.opaque,
            ));
        }
    }
    selection.rejections.extend(reported(
        classification,
        capabilities,
        symbols,
        &unexpressed,
        &Refused {
            reasons: &refused,
            explained: &explained,
        },
        &opaque,
        root_of,
    ));
    selection
}

#[cfg(test)]
mod tests;
