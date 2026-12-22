//! A cell that crosses, a `Cell`, a `RefCell`, a `OnceCell`, a `OnceLock`, a lock or an atomic:
//! moved as what it holds, and where the program goes on holding it as one cell both sides reach
//! by its number, whose value is in the island meanwhile (`wire/cells.rs` of the island's codec). A struct or an enum whose values the island could keep
//! whole is kept there instead, where each read of a cell in it asks nothing of the other side.

use rustc_middle::ty::{GenericArgsRef, Ty, TyKind, TypingEnv};
use rydshift_ir::island::classification::records::{Ways, Writer};
use rydshift_ir::std_item::StdType;

use super::lending::Behind;
use super::{Crosser, Refused, Walked};

impl<'tcx> Crosser<'_, 'tcx> {
    /// Checks that `ty`, a cell of `arguments`, crosses: what it holds is read and written on each
    /// side, however the cell itself crosses.
    pub(super) fn cell(
        &mut self,
        ty: Ty<'tcx>,
        arguments: GenericArgsRef<'tcx>,
        walked: &mut Walked,
    ) -> Result<(), Refused> {
        let Some(held) = arguments.types().next() else {
            return Err(Refused::of(ty, None));
        };
        // An atomic of a pointer holds an address of one side's, which the other cannot reach.
        if self.std_type(ty) == Some(StdType::Atomic)
            && !matches!(held.kind(), TyKind::Bool | TyKind::Int(_) | TyKind::Uint(_))
        {
            return Err(Refused::of(ty, None));
        }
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

    /// Whether `ty` is a cell, a lock or an atomic, which crosses by its number where the program
    /// goes on holding it.
    pub(super) fn is_cell(&self, ty: Ty<'tcx>) -> bool {
        matches!(
            self.std_type(ty),
            Some(
                StdType::Cell
                    | StdType::RefCell
                    | StdType::OnceCell
                    | StdType::OnceLock
                    | StdType::Mutex
                    | StdType::RwLock
                    | StdType::Atomic
            )
        )
    }

    /// Checks that `ty`, a reference to `borrowed` a cell holds, crosses as a copy of what it
    /// refers to, which the side that reads it keeps for the rest of the run: how long the cell
    /// holds it is known of neither side. What changes through it does so in cells that cross,
    /// which the copy is lent for the rest of the run, one cell both sides reach. One to a value
    /// the island keeps refers to it where it is kept, which the program holds as long.
    pub(super) fn borrowed_in_cell(
        &mut self,
        ty: Ty<'tcx>,
        borrowed: Ty<'tcx>,
        walked: &mut Walked,
    ) -> Result<(), Refused> {
        let env = TypingEnv::fully_monomorphized();
        // A strong or weak reference it borrows is the program's, which the island borrows one of
        // that counts nothing; one inside what it borrows would be counted by the copy.
        let counted = matches!(self.std_type(borrowed), Some(StdType::Rc | StdType::Weak));
        let shared = !counted
            && self.holds_within(borrowed, &mut Vec::new(), &|part| {
                matches!(self.std_type(part), Some(StdType::Rc | StdType::Weak))
            });
        let celled = self.holds_within(borrowed, &mut Vec::new(), &|part| self.is_cell(part));
        let kept = self.handle(borrowed, &mut Walked::default());
        if shared
            || !kept && !counted && self.holds_kept(borrowed)
            || !(kept || counted || celled || borrowed.is_freeze(self.tcx(), env))
        {
            return Err(Refused::of(ty, None));
        }
        // One the island keeps is referred to where it is, at the address the program reads.
        if !kept {
            self.addressed(ty, borrowed)?;
        }
        self.referred_in_cell(borrowed, walked)
    }

    /// Checks that `ty`, a mutable reference to `borrowed` a cell holds, crosses as the place it
    /// refers to: a number each side keeps it by, and what is there, which the other side puts
    /// back in the place as the cell's value comes back (`cells/referred.rs` of the codec). What is
    /// there moves out of the island's copy as it goes back, the strong and weak references in it
    /// with it. One to a value the island keeps changes it where it is kept.
    pub(super) fn changed_in_cell(
        &mut self,
        ty: Ty<'tcx>,
        borrowed: Ty<'tcx>,
        walked: &mut Walked,
    ) -> Result<(), Refused> {
        let kept = self.handle(borrowed, &mut Walked::default());
        if !kept && self.holds_kept(borrowed) {
            return Err(Refused::of(ty, None));
        }
        // One the island keeps is referred to where it is, at the address the program reads.
        if !kept {
            self.addressed(ty, borrowed)?;
        }
        self.referred_in_cell(borrowed, walked)
    }

    /// Checks what a reference a cell holds refers to, which crosses by value.
    fn referred_in_cell(&mut self, borrowed: Ty<'tcx>, walked: &mut Walked) -> Result<(), Refused> {
        match borrowed.kind() {
            TyKind::Str => Ok(()),
            TyKind::Slice(element) => self.value(*element, walked, Ways::Both),
            _ => self.value(borrowed, walked, Ways::Both),
        }
    }
}
