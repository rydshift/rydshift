//! The types a linked crate's codec reaches that the crate cannot name: the crate being analysed
//! implements that codec for them, through its own.

use rustc_hir::def_id::{CrateNum, LOCAL_CRATE};
use rustc_middle::ty::AdtDef;
use rydshift_ir::island::classification::records::{RecordKey, Writer};
use rydshift_ir::symbol::{CrateKey, SymbolId};

use super::super::super::linked_place::linked_root;
use super::super::{Crosser, Refused};

impl<'tcx> Crosser<'_, 'tcx> {
    /// What `walk` finds of `adt`, a type that the linked crate whose codec is being walked cannot
    /// name, the crate's own or one of a crate that one does not link: it crosses by the crate's
    /// own codec, through which that crate's is implemented for it here. Nothing where the crate's
    /// own codec is being walked, or that crate writes the type itself.
    pub(in crate::resolve::classify::crossing) fn relayed(
        &mut self,
        adt: AdtDef<'tcx>,
        symbol: SymbolId,
        walk: impl FnOnce(&mut Self) -> Result<(), Refused>,
    ) -> Option<Result<(), Refused>> {
        let Writer::Linked { crate_name, .. } = &self.writer else {
            return None;
        };
        if self.writer_names(adt.did().krate) {
            return None;
        }
        let host = crate_name.clone();
        let key = RecordKey {
            symbol,
            writer: Writer::Own,
        };
        self.relays
            .entry(key.clone())
            .or_default()
            .insert(host.clone());
        let writer = std::mem::replace(&mut self.writer, Writer::Own);
        let crossed = walk(self);
        self.writer = writer;
        if let Some(record) = self.records.get_mut(&key) {
            record.relays.insert(host);
        }
        Some(crossed)
    }

    /// Whether the crate whose codec is being walked is `krate` or links it.
    fn writer_names(&self, krate: CrateNum) -> bool {
        let Writer::Linked { crate_name, root } = &self.writer else {
            return true;
        };
        if krate == LOCAL_CRATE {
            return false;
        }
        let tcx = self.tcx();
        let key_of = |krate: CrateNum| CrateKey(tcx.stable_crate_id(krate).as_u64());
        // Two versions of a crate have one name, and each its own root.
        tcx.crates(())
            .iter()
            .filter(|writer| tcx.crate_name(**writer).as_str() == crate_name)
            .filter(|writer| linked_root(tcx, **writer).is_ok_and(|found| found == *root))
            .any(|writer| {
                *writer == krate || self.resolver.links_to(key_of(*writer), key_of(krate))
            })
    }
}
