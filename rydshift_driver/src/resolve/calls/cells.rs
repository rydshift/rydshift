//! Trait implementations selected by calls on shared pointers and cells.

use rustc_middle::ty::GenericArgsRef;
use rustc_span::Span;
use rydshift_ir::call::Proof;
use rydshift_ir::std_item::StdTrait;
use rydshift_ir::std_item::cell::CellFunction;

use super::super::body::BodyResolver;

impl<'tcx> BodyResolver<'_, 'tcx> {
    /// What a function needs of the value a shared pointer or a cell holds, which is the
    /// first type argument: `make_mut` clones it when it is shared, and `take` leaves its
    /// default behind.
    pub(super) fn cell_impls(
        &mut self,
        function: CellFunction,
        generic_args: GenericArgsRef<'tcx>,
        span: Span,
    ) -> Vec<Proof> {
        match function {
            CellFunction::RcMakeMut => generic_args
                .types()
                .next()
                .map(|held| self.prove(StdTrait::Clone, held, &[], span))
                .into_iter()
                .collect(),
            CellFunction::CellTake | CellFunction::RefCellTake => generic_args
                .types()
                .next()
                .map(|held| self.prove(StdTrait::Default, held, &[], span))
                .into_iter()
                .collect(),
            CellFunction::RcNew
            | CellFunction::RcDeref
            | CellFunction::RcStrongCount
            | CellFunction::RcWeakCount
            | CellFunction::RcDowngrade
            | CellFunction::RcPtrEq
            | CellFunction::WeakNew
            | CellFunction::WeakUpgrade
            | CellFunction::CellNew
            | CellFunction::CellGet
            | CellFunction::CellSet
            | CellFunction::RefCellNew
            | CellFunction::RefCellBorrow
            | CellFunction::RefCellBorrowMut
            | CellFunction::RefCellIntoInner
            | CellFunction::RefCellReplace
            | CellFunction::RcGetMut
            | CellFunction::RcIntoInner
            | CellFunction::RefCellReplaceWith
            | CellFunction::RefMutMap
            | CellFunction::CellGetMut
            | CellFunction::CellFromMut
            | CellFunction::MutexGetMut
            | CellFunction::RwLockGetMut
            | CellFunction::RefDeref
            | CellFunction::RefMutDeref => Vec::new(),
        }
    }
}
