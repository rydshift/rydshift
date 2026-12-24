//! Which of the outermost items set aside are island functions, and why each of the rest
//! cannot be one.

use std::collections::{BTreeMap, BTreeSet};

use super::super::classification::refusals::CannotCross;
use super::super::classification::{Audience, Candidate, Classification, Owner, Reach};
use super::{
    Entry, Export, InstanceEntry, Through, follow, instance_export, is_reached, island_export,
};
use crate::backend::IslandHost;
use crate::island::home::LentText;
use crate::symbol::SymbolId;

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
        return Some(CannotCross::Translated {
            name,
            ty: *translated,
        });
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

/// What an island function is reached as.
#[derive(Clone, Debug)]
pub(super) enum Crossed<'classification> {
    /// One export.
    Whole(&'classification Candidate),
    /// An export for each instance translated code makes of it, by its place among every
    /// instance the crate makes.
    Instances(Vec<(usize, &'classification Candidate)>),
}

impl<'classification> Crossed<'classification> {
    /// Each export's function, with the place of the instance it is.
    pub(super) fn candidates(&self) -> Vec<(Option<usize>, &'classification Candidate)> {
        match self {
            Crossed::Whole(candidate) => vec![(None, *candidate)],
            Crossed::Instances(instances) => instances
                .iter()
                .map(|(place, candidate)| (Some(*place), *candidate))
                .collect(),
        }
    }
}

/// The island functions chosen among the outermost items set aside, and why each of the rest
/// cannot be one.
pub(super) struct Chosen<'classification> {
    pub(super) islands: BTreeMap<SymbolId, Export>,
    pub(super) candidates: BTreeMap<SymbolId, Crossed<'classification>>,
    pub(super) refused: BTreeMap<SymbolId, CannotCross>,
}

impl Chosen<'_> {
    /// The types whose values the island functions give translated code, or take from it.
    pub(super) fn given(&self) -> BTreeSet<SymbolId> {
        self.candidates
            .values()
            .flat_map(Crossed::candidates)
            .flat_map(|(_, candidate)| candidate.handles.iter().copied())
            .collect()
    }

    /// Keeps only what translated code reaches, with `set_aside` set aside: what nothing
    /// translated reaches is compiled into the island with whatever names it, needs no export,
    /// and whether it could have crossed is no matter.
    pub(super) fn reached(
        mut self,
        classification: &Classification,
        set_aside: &BTreeSet<SymbolId>,
    ) -> Self {
        let mut island = set_aside.clone();
        follow(classification, &mut island);
        let reached = |root: &SymbolId| is_reached(*root, classification, &island);
        self.islands.retain(|root, _| reached(root));
        self.candidates.retain(|root, _| reached(root));
        self.refused.retain(|root, _| reached(root));
        self
    }
}

/// What `root` is as an island, or why it cannot be one. A generic function of the package's
/// crate is one at each instance translated code makes of it (`Classification::instances`), where
/// the program can call it at no other; else at host proxies where the program calls it (`Classification::proxied`),
/// and where no proxy can stand in for what it is generic over, at those instances. Where the
/// crates that link it reach it as a dependency's public function, each does from its own island,
/// which instantiates it at the types it names (`instantiated`).
pub(super) fn crossed<'classification>(
    classification: &'classification Classification,
    root: SymbolId,
    set_aside: &BTreeSet<SymbolId>,
) -> Result<Crossed<'classification>, CannotCross> {
    match classification.candidates.get(&root) {
        Some(Ok(candidate)) => Ok(Crossed::Whole(candidate)),
        Some(Err(CannotCross::Generic))
            if !instantiated_by_crates(classification, root, set_aside) =>
        {
            match classification.proxied.get(&root) {
                // An instance the crate makes is of the types its other functions take, which a
                // value made through proxies is not: proxies stand in where the program may call
                // it at what the crate makes no instance at, or where an instance cannot cross.
                // An adapter calls its island function at proxies, and the crates that link a
                // dependency instantiate its functions at what it cannot see.
                Some(Ok(candidate))
                    if classification.adapting.contains(&root)
                        || classification.session.audience == Audience::Crates =>
                {
                    Ok(Crossed::Whole(candidate))
                }
                Some(Ok(candidate)) => {
                    Ok(
                        at_instances(classification, root, set_aside, &CannotCross::Generic)
                            .unwrap_or(Crossed::Whole(candidate)),
                    )
                }
                Some(Err(reason)) => at_instances(classification, root, set_aside, reason),
                None => Err(CannotCross::Generic),
            }
        }
        Some(Err(reason)) => Err(reason.clone()),
        None => Err(CannotCross::NotAFunction),
    }
}

/// `root` at each instance translated code makes of it, given that `set_aside` is not translated:
/// an instance only the island makes is its own. `refused` is why host proxies cannot stand in
/// for what it is generic over.
fn at_instances<'classification>(
    classification: &'classification Classification,
    root: SymbolId,
    set_aside: &BTreeSet<SymbolId>,
    refused: &CannotCross,
) -> Result<Crossed<'classification>, CannotCross> {
    let Some(instances) = classification.instances.get(&root) else {
        return Err(refused.clone());
    };
    let translated = |maker: &SymbolId| !set_aside.contains(maker);
    instances
        .iter()
        .enumerate()
        .filter(|(_, instance)| instance.made_elsewhere || instance.makers.iter().any(translated))
        .map(|(place, instance)| match &instance.candidate {
            Ok(candidate) => Ok((place, candidate)),
            Err(why) => Err(CannotCross::Instance {
                arguments: instance.arguments.clone(),
                why: Box::new(why.clone()),
            }),
        })
        .collect::<Result<Vec<_>, _>>()
        .and_then(|exported| {
            // The program may call it at types and constants no code of the crate says.
            let unknown = classification.session.audience == Audience::Program
                && instantiated_unseen(classification, root, &mut BTreeSet::new());
            if unknown {
                Err(refused.clone())
            } else {
                Ok(Crossed::Instances(exported))
            }
        })
}

/// Whether the program may instantiate `function`, a generic function, at arguments the crate
/// makes no instance at: it is a public function of the package or a trait's method, or a generic
/// function that names it is.
fn instantiated_unseen(
    classification: &Classification,
    function: SymbolId,
    seen: &mut BTreeSet<SymbolId>,
) -> bool {
    if !seen.insert(function) {
        return false;
    }
    match classification.reach.get(&function) {
        Some(Reach::Public(_) | Reach::Everywhere) => true,
        Some(Reach::Named(owners)) => owners.iter().any(|owner| match owner {
            Owner::Item(caller) => {
                matches!(
                    classification.candidates.get(caller),
                    Some(Err(CannotCross::Generic))
                ) && instantiated_unseen(classification, *caller, seen)
            }
            Owner::Module(_) => false,
        }),
        None => false,
    }
}

/// Whether the crates that link this one reach `root`, a dependency's public function, each
/// from its own island: every local caller of it is set aside.
pub(super) fn instantiated_by_crates(
    classification: &Classification,
    root: SymbolId,
    set_aside: &BTreeSet<SymbolId>,
) -> bool {
    classification.session.audience == Audience::Crates
        && matches!(
            classification.reach.get(&root),
            Some(Reach::Public(owners)) if owners
                .iter()
                .all(|owner| matches!(owner, Owner::Item(item) if set_aside.contains(item)))
        )
}

/// Which of `roots` are island functions, given that the values of `opaque` stay in the
/// island and `set_aside` is set aside.
pub(super) fn choose<'classification>(
    classification: &'classification Classification,
    host: &IslandHost,
    roots: &BTreeSet<SymbolId>,
    opaque: &BTreeSet<SymbolId>,
    set_aside: &BTreeSet<SymbolId>,
) -> Chosen<'classification> {
    let mut chosen = Chosen {
        islands: BTreeMap::new(),
        candidates: BTreeMap::new(),
        refused: BTreeMap::new(),
    };
    for root in roots {
        let crossed = crossed(classification, *root, set_aside).and_then(|crossed| {
            let refused = crossed
                .candidates()
                .into_iter()
                .find_map(|(_, candidate)| refusal(candidate, host, classification, opaque));
            match refused {
                Some(reason) => Err(reason),
                None => Ok(crossed),
            }
        });
        match crossed {
            Ok(crossed) => {
                let session = &classification.session;
                let through = match &crossed {
                    Crossed::Whole(candidate) => Through::Whole {
                        entry: Entry {
                            name: island_export(session, *root),
                            convention: candidate.crossing.convention(),
                            order: candidate.order.clone(),
                            goes_home: candidate.crossing.goes_home(),
                            lent_text: lent_text(classification, *root),
                            lent_values: candidate.lent_values,
                            lent_layouts: candidate.lent_layouts.clone(),
                            params: candidate.names.clone(),
                        },
                        forwarded: forwarded(candidate),
                    },
                    Crossed::Instances(instances) => Through::Instances(
                        instances
                            .iter()
                            .map(|(place, candidate)| InstanceEntry {
                                place: *place,
                                entry: Entry {
                                    name: instance_export(session, *root, *place),
                                    convention: candidate.crossing.convention(),
                                    order: candidate.order.clone(),
                                    goes_home: candidate.crossing.goes_home(),
                                    lent_text: lent_text(classification, *root),
                                    lent_values: candidate.lent_values,
                                    lent_layouts: candidate.lent_layouts.clone(),
                                    params: candidate.names.clone(),
                                },
                                forwarded: (!candidate.proxies.is_empty())
                                    .then(|| forwarded(candidate)),
                            })
                            .collect(),
                    ),
                };
                chosen.candidates.insert(*root, crossed);
                chosen.islands.insert(
                    *root,
                    Export {
                        symbol: *root,
                        through,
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

/// The ordinal of each method `candidate`'s proxies forward, in the order the island numbers
/// them.
fn forwarded(candidate: &Candidate) -> Vec<u32> {
    candidate
        .proxies
        .slots
        .iter()
        .flat_map(|slot| &slot.implementations)
        .flat_map(|implementation| &implementation.methods)
        .map(|method| method.ordinal)
        .collect()
}

/// How the export of `root` is lent text: with where it lies in the program, where its code reads
/// an address or its answer may borrow what it is lent.
fn lent_text(classification: &Classification, root: SymbolId) -> LentText {
    if classification.reads_addresses.contains(&root) {
        LentText::Placed
    } else if classification.gives_lent.contains(&root) {
        LentText::GivenBack
    } else {
        LentText::Copied
    }
}
