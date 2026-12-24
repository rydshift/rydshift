//! Selection: which items a back end cannot translate, given what it expresses.

mod adapting;
mod build;
mod choose;
mod kept;
mod names;
mod platform;
mod promote;
mod report;
mod shared;

use std::collections::{BTreeMap, BTreeSet};

use super::classification::crossing::LentValues;
use super::classification::handles::{HandleHosting, Instances};
use super::classification::refusals::CannotCross;
use super::classification::{Classification, Hosting, ItemNeeds, Owner, Reach};
use super::lent_layouts::LentLayout;
use super::manifest::IslandBuild;
use crate::adt::{Opaque, Pointer};
use crate::backend::{Capabilities, IslandSupport};
use crate::island::home::{Convention, LentText, ReadOrder};
use crate::need::NeedSite;
use crate::symbol::{ModuleId, SpanId, SymbolId, SymbolTable};
use adapting::adapting;
use build::{Exporting, build};
use choose::choose;
use kept::{internal_methods, keep_pointing, visible_types};
use names::{copy_export, instance_export, island_export, release_export};
use platform::platform_calls;
use promote::{instantiated, island_callers_refused, promote_callers, row_callers};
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
    /// The public functions set aside that code outside the crate reaches from its own island,
    /// which calls each there.
    pub instantiated: BTreeSet<SymbolId>,
    /// The types of the crate that keep a function set aside from being an island function, and
    /// whose values do not stay in the island yet: a handle holds any value, so they stay there,
    /// and the crate is classified again with them seeded, until there are none.
    pub seeds: BTreeSet<SymbolId>,
    /// The functions set aside that cross by an adapter the crate was not analysed with, and why
    /// each island function an adapter calls that cannot be one cannot: the crate is analysed
    /// again with the first adapted, and the functions of the others not.
    pub adapts: BTreeSet<SymbolId>,
    pub unadapted: BTreeMap<SymbolId, CannotCross>,
    /// How the island those are exports of is built, when there are any.
    pub build: Option<IslandBuild>,
    pub rejections: Vec<Rejection>,
}

/// An island function as selection leaves it.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Export {
    /// The island function it reaches.
    pub symbol: SymbolId,
    pub through: Through,
}

/// What an island function is reached through.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Through {
    Whole {
        entry: Entry,
        /// The ordinal of each method the function's proxies forward, in the order the island
        /// numbers them: empty where the function is not generic.
        forwarded: Vec<u32>,
    },
    /// An export for each instance translated code makes of it.
    Instances(Vec<InstanceEntry>),
}

/// The export of one instance of a generic function.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct InstanceEntry {
    /// The instance's place among those rustc makes of the function
    /// (`Classification::instances`).
    pub place: usize,
    pub entry: Entry,
    /// The ordinal of each method its proxies forward, where it is an instance at its constants
    /// alone, each type it is generic over a host proxy.
    pub forwarded: Option<Vec<u32>>,
}

/// An export: its name, how its values cross, and the name each parameter was given.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Entry {
    pub name: String,
    pub convention: Convention,
    pub order: ReadOrder,
    /// What `IslandExport::goes_home` says.
    pub goes_home: Vec<u32>,
    pub lent_text: LentText,
    pub lent_values: LentValues,
    pub lent_layouts: Vec<LentLayout>,
    pub params: Vec<String>,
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
        Some(Reach::Public(_) | Reach::Everywhere) | None => true,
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
                Reach::Public(_) | Reach::Everywhere => false,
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
    // What names a linked crate's generic code that only an island runs instantiates it there.
    selection.rejections.extend(island_callers_refused(
        classification,
        capabilities,
        symbols,
    ));
    if let IslandSupport::Enabled(host) = &capabilities.islands {
        selection.set_aside.extend(
            classification
                .island_callers
                .keys()
                .filter_map(|owner| match owner {
                    Owner::Item(symbol) => Some(*symbol),
                    Owner::Module(_) => None,
                })
                // The program's half of an island value is no code the island has.
                .filter(|symbol| !classification.anchored.contains(symbol)),
        );
        // A seeded type that cannot be held by a handle keeps its values translated, and the
        // item of its impl that could not be an island function says why.
        selection.set_aside.extend(
            classification
                .seeded
                .iter()
                .filter(|adt| matches!(classification.handles.get(adt), Some(Ok(_)))),
        );
        promote_callers(classification, host, &mut selection.set_aside);
    }
    // A type that is set aside keeps its values in the island when there is one, and
    // translated code holds them by handles: whatever reaches the representation of one is
    // set aside with it. A static that holds state, once island code names it, takes what
    // names it to the island, and that may reach the representation of another such type. So
    // may a type that holds a raw pointer, once island code reaches its representation.
    let mut opaque: BTreeSet<SymbolId> = BTreeSet::new();
    if matches!(capabilities.islands, IslandSupport::Enabled(_)) {
        loop {
            let before = selection.set_aside.len();
            share_state(classification, &mut selection.set_aside);
            keep_pointing(classification, &mut selection.set_aside);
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
            // A linked type's fields are reached by this crate's own code set aside, which the
            // program's one island compiles beside the crate that declares it.
            for owner in opaque
                .iter()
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
        // A type that keeps its values in the island builds them there, by a constructor, for
        // what cannot run in the island itself.
        selection.set_aside.extend(
            classification
                .constructors
                .iter()
                .filter(|(_, adt)| opaque.contains(adt))
                .map(|(constructor, _)| *constructor),
        );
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
            let chosen = choose(classification, host, &roots, &opaque, &set_aside)
                .reached(classification, &set_aside);
            // A caller that would lend a row it holds as a slice of kept values runs in the
            // island instead, with whatever only it names.
            let callers = row_callers(classification, &chosen.candidates, &set_aside);
            if !callers.is_empty() {
                selection.set_aside.extend(callers);
                follow(classification, &mut selection.set_aside);
                continue;
            }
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
        let island_only = instantiated(classification, &mut refused, &selection.set_aside);
        // A type a refusal names that a handle could hold keeps its values in the island, and
        // the next selection exports what was refused at its handles. So does one that code
        // only an island runs takes or gives where no other crate could build it to cross.
        let seed = |reason: &CannotCross| {
            reason.seed().filter(|adt| {
                symbols.is_own(*adt)
                    && !classification.seeded.contains(adt)
                    && !opaque.contains(adt)
                    && !matches!(classification.handles.get(adt), Some(Err(_)))
            })
        };
        selection.seeds = refused
            .values()
            .filter_map(seed)
            .chain(
                island_only
                    .values()
                    .filter_map(seed)
                    .filter(|adt| classification.sealed.contains(adt)),
            )
            .collect();
        selection.instantiated = island_only.into_keys().collect();
        (selection.adapts, selection.unadapted) = adapting(classification, &refused);
        let exported: Vec<Exporting<'_>> = chosen
            .candidates
            .iter()
            .flat_map(|(symbol, crossed)| {
                let session = &classification.session;
                crossed
                    .candidates()
                    .into_iter()
                    .map(|(place, candidate)| match place {
                        Some(place) => Exporting {
                            name: instance_export(session, *symbol, place),
                            function: format!("island_{}_{place}", symbol.index),
                            candidate,
                        },
                        None => Exporting {
                            name: island_export(session, *symbol),
                            function: format!("island_{}", symbol.index),
                            candidate,
                        },
                    })
            })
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
                            pointer: handle.pointer,
                            instances: handle.instances.instances(),
                        },
                        HandleHosting::Local { .. } => Opaque {
                            drop: None,
                            copy: None,
                            pointer: handle.pointer,
                            instances: handle.instances.instances(),
                        },
                        HandleHosting::Dependency { release, copy } => Opaque {
                            drop: release.clone(),
                            copy: copy.clone(),
                            pointer: handle.pointer,
                            instances: handle.instances.instances(),
                        },
                    },
                    // Generated code holds no value of a type refused as one an island keeps.
                    Some(Err(_)) | None => Opaque {
                        drop: None,
                        copy: None,
                        pointer: Pointer::Thin,
                        instances: Instances::Alike,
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
            island: &selection.set_aside,
        },
        &opaque,
        root_of,
    ));
    selection
}

#[cfg(test)]
mod tests;
