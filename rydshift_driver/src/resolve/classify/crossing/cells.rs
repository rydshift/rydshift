//! A `Cell` or a `RefCell` that crosses: moved as what it holds, and where the program goes on
//! holding it as one cell both sides reach by its number, whose value is in the island meanwhile
//! (`wire/cells.rs` of the island's codec). A struct or an enum whose values the island could keep
//! whole is kept there instead, where each read of a cell in it asks nothing of the other side.

use rustc_middle::ty::{GenericArgsRef, Ty, TyKind, TypingEnv};
use rydshift_ir::island::classification::records::{Ways, Writer};
use rydshift_ir::std_item::StdType;

use super::lending::Behind;
use super::{Crosser, Refused, Walked};

impl<'tcx> Crosser<'_, 'tcx> {
    /// Checks that `ty`, a `Cell` or a `RefCell` of `arguments`, crosses: what it holds is read
    /// and written on each side, however the cell itself crosses.
    pub(super) fn cell(
        &mut self,
        ty: Ty<'tcx>,
        arguments: GenericArgsRef<'tcx>,
        walked: &mut Walked,
    ) -> Result<(), Refused> {
        let Some(held) = arguments.types().next() else {
            return Err(Refused::of(ty, None));
        };
        // The cells another crate's codec numbers are not this crate's to ask for.
        if self.keepable > 0 || self.writer != Writer::Own {
            return Err(Refused::of(ty, None));
        }
        let celled = std::mem::replace(&mut self.celled, true);
        let walked_held = self.where_it_is(Behind::Moved, |crosser| {
            crosser.value(held, walked, Ways::Both)
        });
        self.celled = celled;
        walked_held
    }

    /// Checks that `ty`, a reference to `borrowed` a cell holds, crosses as a copy of what it
    /// refers to, which the side that reads it keeps for the rest of the run: how long the cell
    /// holds it is known of neither side.
    pub(super) fn borrowed_in_cell(
        &mut self,
        ty: Ty<'tcx>,
        borrowed: Ty<'tcx>,
        walked: &mut Walked,
    ) -> Result<(), Refused> {
        let env = TypingEnv::fully_monomorphized();
        let shared = self.holds_within(borrowed, &mut Vec::new(), &|part| {
            matches!(self.std_type(part), Some(StdType::Rc | StdType::Weak))
        });
        if shared || self.holds_kept(borrowed) || !borrowed.is_freeze(self.tcx(), env) {
            return Err(Refused::of(ty, None));
        }
        self.addressed(ty, borrowed)?;
        match borrowed.kind() {
            TyKind::Str => Ok(()),
            TyKind::Slice(element) => self.value(*element, walked, Ways::Both),
            _ => self.value(borrowed, walked, Ways::Both),
        }
    }
}
