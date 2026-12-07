//! Which of the outermost items set aside are island functions, and why each of the rest
//! cannot be one.

use std::collections::{BTreeMap, BTreeSet};

use super::super::classification::refusals::CannotCross;
use super::super::classification::{Audience, Candidate, Classification, Owner, Reach};
use super::{Export, follow, is_reached, island_export};
use crate::backend::IslandHost;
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

/// The island functions chosen among the outermost items set aside, and why each of the rest
/// cannot be one.
pub(super) struct Chosen<'classification> {
    pub(super) islands: BTreeMap<SymbolId, Export>,
    pub(super) candidates: BTreeMap<SymbolId, &'classification Candidate>,
    pub(super) refused: BTreeMap<SymbolId, CannotCross>,
}

impl Chosen<'_> {
    /// The types whose values the island functions give translated code, or take from it.
    pub(super) fn given(&self) -> BTreeSet<SymbolId> {
        self.candidates
            .values()
            .flat_map(|candidate| candidate.handles.iter().copied())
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

/// What `root` is as an island, or why it cannot be one. A generic function is one at host
/// proxies where the program calls it (`Classification::proxied`), but where the crates that
/// link it reach it as a dependency's public function, each from its own island, which
/// instantiates it at the types it names (`instantiated`).
pub(super) fn crossed<'classification>(
    classification: &'classification Classification,
    root: SymbolId,
    set_aside: &BTreeSet<SymbolId>,
) -> Result<&'classification Candidate, CannotCross> {
    match classification.candidates.get(&root) {
        Some(Ok(candidate)) => Ok(candidate),
        Some(Err(CannotCross::Generic))
            if !instantiated_by_crates(classification, root, set_aside) =>
        {
            match classification.proxied.get(&root) {
                Some(Ok(candidate)) => Ok(candidate),
                Some(Err(reason)) => Err(reason.clone()),
                None => Err(CannotCross::Generic),
            }
        }
        Some(Err(reason)) => Err(reason.clone()),
        None => Err(CannotCross::NotAFunction),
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
        let crossed =
            crossed(classification, *root, set_aside).and_then(|candidate| {
                match refusal(candidate, host, classification, opaque) {
                    Some(reason) => Err(reason),
                    None => Ok(candidate),
                }
            });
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
                        forwarded: candidate
                            .proxies
                            .slots
                            .iter()
                            .flat_map(|slot| &slot.implementations)
                            .flat_map(|implementation| &implementation.methods)
                            .map(|method| method.ordinal)
                            .collect(),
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
