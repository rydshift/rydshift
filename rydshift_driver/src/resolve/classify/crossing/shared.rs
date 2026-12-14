//! An `Rc`, an `Arc` or a weak reference to what either holds, whose value crosses as bytes: one
//! allocation the program and the island share, by a link either side names it by, each side with
//! a copy of the value and the island holding a phantom reference for each the program holds
//! (`wire/shared.rs` of the island's codec). A value changes only through its one strong reference,
//! so a side that holds one holds the value as it is. The cells in it are the island's copy's, and
//! so are the references it holds.

use rustc_middle::ty::{GenericArgsRef, Ty, TyKind};
use rydshift_ir::island::classification::records::Ways;
use rydshift_ir::island::classification::refusals::Why;

use super::{Crosser, Refused, Walked, is_global_allocator};

impl<'tcx> Crosser<'_, 'tcx> {
    /// Checks that `ty`, a reference of `arguments` to a shared allocation, crosses as one the
    /// program and the island share.
    pub(super) fn shared(
        &mut self,
        ty: Ty<'tcx>,
        arguments: GenericArgsRef<'tcx>,
        walked: &mut Walked,
    ) -> Result<(), Refused> {
        let tcx = self.tcx();
        let mut types = arguments.types();
        let Some(held) = types.next() else {
            return Err(Refused::of(ty, None));
        };
        if types
            .next()
            .is_some_and(|allocator| !is_global_allocator(tcx, allocator))
        {
            return Err(Refused::of(ty, None));
        }
        // What stays in the island, or keeps a part of itself there, has no copy to share.
        if self.holds_kept(held) || self.holds_io_error(held) {
            return Err(Refused::of(held, Some(Why::SharedWithin)));
        }
        // Each side reads the value as the other first shares it, so it crosses both ways,
        // whichever way the allocation does.
        match held.kind() {
            TyKind::Str => Ok(()),
            TyKind::Slice(element) => self.value(*element, walked, Ways::Both),
            _ => self.value(held, walked, Ways::Both),
        }
    }
}
