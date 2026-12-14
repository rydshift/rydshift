//! An associated type of one of a node's traits, told apart from the same associated type of the
//! trait at other arguments: `Residual<bool>::TryType` is not `Residual<Option<T>>::TryType`.

use rustc_hir::def_id::DefId;
use rustc_middle::ty::{AliasTy, GenericArgsRef, TraitRef, Ty, TyCtxt};
use rustc_type_ir::fold_regions;

use super::super::printed;
use super::Node;

/// The associated type `item` of its trait at `args`, the trait's self type first.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub(in crate::resolve) struct Associated<'tcx> {
    pub(super) item: DefId,
    pub(super) args: GenericArgsRef<'tcx>,
}

impl<'tcx> Associated<'tcx> {
    /// Lifetimes tell no two apart: the arguments are kept without them.
    pub(in crate::resolve) fn new(
        tcx: TyCtxt<'tcx>,
        item: DefId,
        args: GenericArgsRef<'tcx>,
    ) -> Self {
        Associated {
            item,
            args: fold_regions(tcx, args, |_, _| tcx.lifetimes.re_erased),
        }
    }

    /// The associated type `alias` projects, where it is one.
    pub(super) fn projected(tcx: TyCtxt<'tcx>, alias: AliasTy<'tcx>) -> Option<Self> {
        let item = alias.kind.try_to_projection()?;
        Some(Associated::new(tcx, item, alias.args))
    }

    /// Whether it is an associated type of `trait_ref`.
    pub(super) fn of(&self, tcx: TyCtxt<'tcx>, trait_ref: TraitRef<'tcx>) -> bool {
        tcx.parent(self.item) == trait_ref.def_id
            && self.args == fold_regions(tcx, trait_ref.args, |_, _| tcx.lifetimes.re_erased)
    }

    /// How a family's key writes it: its name, and the trait's arguments past its self type.
    pub(super) fn keyed(&self, tcx: TyCtxt<'tcx>) -> String {
        let past: Vec<String> = self.args.iter().skip(1).map(printed).collect();
        format!("::{}<{}>", tcx.item_name(self.item), past.join(", "))
    }
}

impl<'tcx> Node<'tcx> {
    /// What the node's bounds fix `associated` to. Where they name it at arguments written
    /// otherwise, as a fixed type settled, the one of its item is the one it is.
    pub(in crate::resolve) fn fixed_at(&self, associated: &Associated<'tcx>) -> Option<Ty<'tcx>> {
        self.fixed
            .get(associated)
            .or_else(|| alone(self.fixed.iter(), associated.item))
            .copied()
    }

    /// The island value `associated` is, where the node's bounds leave it free.
    pub(super) fn free_at(&self, associated: &Associated<'tcx>) -> Option<usize> {
        self.free
            .get(associated)
            .or_else(|| alone(self.free.iter(), associated.item))
            .copied()
    }
}

/// The value of the one entry of `item`, where only one is of it.
fn alone<'map, 'tcx, Value>(
    entries: impl Iterator<Item = (&'map Associated<'tcx>, &'map Value)>,
    item: DefId,
) -> Option<&'map Value>
where
    'tcx: 'map,
{
    let mut of_item = entries.filter(|(associated, _)| associated.item == item);
    let (_, first) = of_item.next()?;
    of_item.next().is_none().then_some(first)
}
