//! The proofs the crate has made, kept by what each is made of, and what reaches each: the items
//! that asked for it and the proofs that hold it. A proof of concrete types is one proof for every
//! item that proves it, so what fails where a demand made in it is settled fails each of them.

use rustc_data_structures::fx::{FxHashMap, FxHashSet};
use rustc_hir::def_id::DefId;
use rydshift_ir::call::Proof;

use super::proved::ProvedKey;
use crate::resolve::Resolver;

/// What reaches a proof made: the items that asked for it, and the proofs being made that held it.
#[derive(Default)]
struct Made {
    askers: Vec<DefId>,
    holders: Vec<usize>,
}

#[derive(Default)]
pub(in crate::resolve) struct Proved<'tcx> {
    /// Each proof kept, and the number it was made as.
    kept: FxHashMap<ProvedKey<'tcx>, (Proof, usize)>,
    /// What reaches each proof made, by the number it was made as.
    made: Vec<Made>,
    /// The proofs being made, innermost last.
    making: Vec<usize>,
}

impl Proved<'_> {
    /// Records that the proof being made, or `owner` where none is, reaches the proof `made`.
    fn reached(&mut self, made: usize, owner: DefId) {
        let holder = self.making.last().copied();
        let Some(entry) = self.made.get_mut(made) else {
            return;
        };
        match holder {
            Some(holder) if entry.holders.last() != Some(&holder) => entry.holders.push(holder),
            None if entry.askers.last() != Some(&owner) => entry.askers.push(owner),
            Some(_) | None => {}
        }
    }
}

impl<'tcx> Resolver<'tcx> {
    /// The proof kept as `key`, now reached by `owner` too, or by the proof being made.
    pub(in crate::resolve) fn kept_proof(
        &self,
        key: &ProvedKey<'tcx>,
        owner: DefId,
    ) -> Option<Proof> {
        let mut proved = self.proved.borrow_mut();
        let (proof, made) = proved
            .kept
            .get(key)
            .map(|(proof, made)| (proof.clone(), *made))?;
        proved.reached(made, self.tcx.typeck_root_def_id(owner));
        Some(proof)
    }

    /// Begins making a proof `owner` asks for, or the proof being made does, and gives the
    /// number it is made as.
    pub(in crate::resolve) fn begin_proof(&self, owner: DefId) -> usize {
        let mut proved = self.proved.borrow_mut();
        let made = proved.made.len();
        proved.made.push(Made::default());
        proved.reached(made, self.tcx.typeck_root_def_id(owner));
        proved.making.push(made);
        made
    }

    /// Ends making the proof begun as `made`, which is kept as `kept` names, where it does.
    pub(in crate::resolve) fn end_proof(
        &self,
        made: usize,
        kept: Option<(ProvedKey<'tcx>, Proof)>,
    ) {
        let mut proved = self.proved.borrow_mut();
        proved.making.pop();
        if let Some((key, proof)) = kept {
            proved.kept.insert(key, (proof, made));
        }
    }

    /// The proof being made, which a site demanded now is of.
    pub(in crate::resolve) fn proof_being_made(&self) -> Option<usize> {
        self.proved.borrow().making.last().copied()
    }

    /// Every item that reaches the proof made as `made`, through the proofs that hold it.
    pub(in crate::resolve) fn items_reaching(&self, made: usize) -> Vec<DefId> {
        let proved = self.proved.borrow();
        let mut met = FxHashSet::default();
        let mut pending = vec![made];
        let mut owners = Vec::new();
        let mut charged = FxHashSet::default();
        while let Some(current) = pending.pop() {
            if !met.insert(current) {
                continue;
            }
            let Some(entry) = proved.made.get(current) else {
                continue;
            };
            owners.extend(
                entry
                    .askers
                    .iter()
                    .copied()
                    .filter(|owner| charged.insert(*owner)),
            );
            pending.extend(entry.holders.iter().copied());
        }
        owners
    }
}
