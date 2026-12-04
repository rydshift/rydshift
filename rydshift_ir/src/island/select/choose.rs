//! Which of the outermost items set aside are island functions, and why each of the rest
//! cannot be one.

use std::collections::{BTreeMap, BTreeSet};

use super::super::classification::refusals::CannotCross;
use super::super::classification::{Candidate, Classification};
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

/// Which of `roots` are island functions, given that the values of `opaque` stay in the
/// island.
pub(super) fn choose<'classification>(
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
