//! The proofs the crate has made, kept by what each is made of, and what reaches each: the items
//! that asked for it and the proofs that hold it. A proof of concrete types is one proof for every
//! item that proves it, so what fails where a demand made in it is settled fails each of them.

mod reaches;

use rustc_data_structures::fx::FxHashMap;
use rustc_hir::def_id::DefId;
use rydshift_ir::call::Proof;

use super::proved::ProvedKey;
use crate::resolve::Resolver;
use reaches::Reaches;

#[derive(Default)]
pub(in crate::resolve) struct Proved<'tcx> {
    /// Each proof kept, and the number it was made as.
    kept: FxHashMap<ProvedKey<'tcx>, (Proof, usize)>,
    /// What reaches each proof made.
    reaches: Reaches<DefId>,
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
        proved
            .reaches
            .reached(made, self.tcx.typeck_root_def_id(owner));
        Some(proof)
    }

    /// Begins making a proof `owner` asks for, or the proof being made does, and gives the
    /// number it is made as.
    pub(in crate::resolve) fn begin_proof(&self, owner: DefId) -> usize {
        self.proved
            .borrow_mut()
            .reaches
            .begin(self.tcx.typeck_root_def_id(owner))
    }

    /// Ends making the proof begun as `made`, which is kept as `kept` names, where it does.
    pub(in crate::resolve) fn end_proof(
        &self,
        made: usize,
        kept: Option<(ProvedKey<'tcx>, Proof)>,
    ) {
        let mut proved = self.proved.borrow_mut();
        proved.reaches.end();
        if let Some((key, proof)) = kept {
            proved.kept.insert(key, (proof, made));
        }
    }

    /// The proof being made, which a site demanded now is of.
    pub(in crate::resolve) fn proof_being_made(&self) -> Option<usize> {
        self.proved.borrow().reaches.being_made()
    }

    /// Every item that reaches the proof made as `made`, through the proofs that hold it.
    pub(in crate::resolve) fn items_reaching(&self, made: usize) -> Vec<DefId> {
        self.proved.borrow().reaches.items_reaching(made)
    }
}
