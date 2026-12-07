//! A hash map or set of the standard library that crosses as its entries, and the `RandomState`
//! it hashes with, which crosses as its keys. A map of `RandomState` keeps its entries in the
//! order they were inserted where an island's tables do, as a translated map of that hasher keeps
//! them, so its entries rebuilt in that order on the other side, with its hasher's keys and its
//! room, are the same map.

use rustc_middle::ty::{GenericArgsRef, Ty};
use rydshift_ir::backend::IslandTables;
use rydshift_ir::island::classification::records::Ways;
use rydshift_ir::island::classification::refusals::Why;
use rydshift_ir::std_item::StdType;

use super::{Crosser, Refused, Walked, compared_plainly, is_global_allocator, std_type_of};

impl<'tcx> Crosser<'_, 'tcx> {
    /// Whether the build's islands keep the maps of `RandomState` in insertion order.
    fn insertion_ordered(&self) -> bool {
        self.crossing.map(|crossing| crossing.tables) == Some(IslandTables::InsertionOrdered)
    }

    /// Checks that `ty`, the standard library's `RandomState`, crosses as its keys.
    pub(super) fn random_state(&self, ty: Ty<'tcx>) -> Result<(), Refused> {
        if self.insertion_ordered() {
            Ok(())
        } else {
            Err(Refused::of(ty, Some(Why::HiddenKeys)))
        }
    }

    /// Checks that `ty`, a hash map or set of `arguments` whose first `held` are the values it
    /// holds, crosses as its entries `ways`.
    pub(super) fn hashed(
        &mut self,
        ty: Ty<'tcx>,
        arguments: GenericArgsRef<'tcx>,
        held: usize,
        walked: &mut Walked,
        ways: Ways,
    ) -> Result<(), Refused> {
        let tcx = self.tcx();
        let ordered = self.insertion_ordered();
        let randomized = arguments
            .types()
            .nth(held)
            .is_some_and(|state| std_type_of(tcx, state) == Some(StdType::RandomState));
        if !ordered || !randomized {
            return Err(Refused::of(ty, Some(Why::HashedPlaces)));
        }
        if arguments
            .types()
            .skip(held)
            .nth(1)
            .is_some_and(|allocator| !is_global_allocator(tcx, allocator))
        {
            return Err(Refused::of(ty, None));
        }
        // Each side hashes the keys again as it rebuilds the map.
        if let Some(key) = arguments.types().next()
            && !compared_plainly(tcx, key)
        {
            return Err(Refused::of(key, Some(Why::ComparedKey)));
        }
        arguments
            .types()
            .take(held)
            .try_for_each(|argument| self.value(argument, walked, ways))
    }
}
