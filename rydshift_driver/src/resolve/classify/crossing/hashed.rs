//! A hash map or set of the standard library that crosses as its entries, and the `RandomState`
//! it hashes with, which crosses as its keys. A map of `RandomState` keeps its entries in the
//! order they were inserted in an island's tables (`IslandCrossing`), as a translated map of that
//! hasher keeps them, so its entries rebuilt in that order on the other side, with its hasher's
//! keys and its room, are the same map.

use rustc_middle::ty::{GenericArgsRef, Ty};
use rydshift_ir::island::classification::records::Ways;
use rydshift_ir::island::classification::refusals::Why;
use rydshift_ir::std_item::StdType;

use super::{Crosser, Refused, Walked, compared_plainly, is_global_allocator, std_type_of};

impl<'tcx> Crosser<'_, 'tcx> {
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
        self.rebuilt_by_hash(ty, arguments, held)?;
        arguments
            .types()
            .take(held)
            .try_for_each(|argument| self.value(argument, walked, ways))
    }

    /// Checks that `ty`, a hash map or set of `arguments` whose first `held` are the values it
    /// holds, is rebuilt on the other side as it was.
    pub(super) fn rebuilt_by_hash(
        &self,
        ty: Ty<'tcx>,
        arguments: GenericArgsRef<'tcx>,
        held: usize,
    ) -> Result<(), Refused> {
        let tcx = self.tcx();
        let randomized = arguments
            .types()
            .nth(held)
            .is_some_and(|state| std_type_of(tcx, state) == Some(StdType::RandomState));
        if !randomized {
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
        Ok(())
    }

    /// Checks that `ty`, an ordered map or set of `arguments` whose first `held` are the values
    /// it holds, is rebuilt on the other side by comparing its keys.
    pub(super) fn rebuilt_in_order(
        &self,
        ty: Ty<'tcx>,
        arguments: GenericArgsRef<'tcx>,
        held: usize,
    ) -> Result<(), Refused> {
        let tcx = self.tcx();
        if let Some(key) = arguments.types().next()
            && !compared_plainly(tcx, key)
        {
            return Err(Refused::of(key, Some(Why::ComparedKey)));
        }
        match arguments.types().nth(held) {
            Some(allocator) if !is_global_allocator(tcx, allocator) => Err(Refused::of(ty, None)),
            Some(_) | None => Ok(()),
        }
    }
}
