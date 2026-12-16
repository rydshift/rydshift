//! The slot of the function that registers a trait object both sides share allocations of
//! (`adapters/objects.rs`), whose proxy the island holds the program's objects of it as.

use rustc_middle::ty::{self, Ty, TyCtxt};
use rydshift_ir::std_item::StdType;

use super::super::super::std_type_of;
use super::super::adapters::objects::registered_key;
use super::Slots;

impl<'tcx> Slots<'tcx> {
    /// Whether `pointer` is an `Rc` or an `Arc`, one `StdType`, of the slot of a function that registers a trait
    /// object, which the allocation of the program's object is.
    pub(in crate::resolve) fn shares_object(&self, tcx: TyCtxt<'tcx>, pointer: Ty<'tcx>) -> bool {
        let ty::Adt(_, arguments) = pointer.kind() else {
            return false;
        };
        std_type_of(tcx, pointer) == Some(StdType::Rc)
            && registered_key(tcx.item_name(self.def.to_def_id()).as_str()).is_some()
            && arguments
                .types()
                .next()
                .is_some_and(|held| self.place(tcx, held).is_some())
    }
}
