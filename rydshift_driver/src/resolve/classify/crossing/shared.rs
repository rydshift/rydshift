//! An `Rc` or an `Arc` whose value crosses as bytes: one allocation the program and the island
//! share, by a link either side names it by, each side with a copy of the value and the
//! island holding a phantom reference for each the program holds (`wire/shared.rs` of the
//! island's codec). A value changes only through its one strong reference, so a side that holds
//! one holds the value as it is: a value that changes through a shared reference would part
//! from its copy, and so would what each copy holds of its own.

use rustc_middle::ty::{GenericArgsRef, Ty, TyKind, TypingEnv};
use rydshift_ir::island::classification::records::Ways;
use rydshift_ir::island::classification::refusals::Why;

use super::{Crosser, Refused, Walked, is_global_allocator};

/// What holds a shared allocation being walked.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Sharing {
    /// The side it crosses to holds it, or reads it through a reference the other side shows.
    Held,
    /// The value of another shared allocation holds it.
    Within,
}

impl<'tcx> Crosser<'_, 'tcx> {
    /// Checks that `ty`, an `Rc` or an `Arc` of `arguments`, crosses as an allocation the
    /// program and the island share.
    pub(super) fn shared(
        &mut self,
        ty: Ty<'tcx>,
        arguments: GenericArgsRef<'tcx>,
        walked: &mut Walked,
    ) -> Result<(), Refused> {
        let tcx = self.tcx();
        match self.sharing {
            Sharing::Held => {}
            Sharing::Within => return Err(Refused::of(ty, Some(Why::SharedWithin))),
        }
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
        if !held.is_freeze(tcx, TypingEnv::fully_monomorphized()) {
            return Err(Refused::of(held, Some(Why::SharedInterior)));
        }
        // What stays in the island, or keeps a part of itself there, has no copy to share.
        if self.holds_kept(held) || self.holds_io_error(held) {
            return Err(Refused::of(held, Some(Why::SharedWithin)));
        }
        // A slice's copy is let go of as it drops, so no element of it may run the program's
        // destructor.
        if let TyKind::Slice(element) = held.kind()
            && self.holds_within(*element, &mut Vec::new(), &|part| {
                matches!(part.kind(), TyKind::Adt(adt, _) if tcx.adt_destructor(adt.did()).is_some() && self.std_type(part).is_none())
            })
        {
            return Err(Refused::of(*element, Some(Why::SharedDestructor)));
        }
        // Each side reads the value over its copy and writes it as it hands a reference over, so
        // the value crosses both ways, whichever way the allocation does.
        let outer = std::mem::replace(&mut self.sharing, Sharing::Within);
        let walked_held = match held.kind() {
            TyKind::Str => Ok(()),
            TyKind::Slice(element) => self.value(*element, walked, Ways::Both),
            _ => self.value(held, walked, Ways::Both),
        };
        self.sharing = outer;
        walked_held
    }
}
