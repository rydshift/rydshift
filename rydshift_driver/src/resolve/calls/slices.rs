//! Trait implementations selected by slice calls.

use rustc_hir::def_id::DefId;
use rustc_middle::ty::{GenericArgsRef, Ty};
use rustc_span::Span;
use rydshift_ir::call::Proof;
use rydshift_ir::std_item::StdTrait;
use rydshift_ir::std_item::slice::SliceFunction;
use rydshift_ir::std_item::traits::ViewTrait;

use super::super::body::BodyResolver;
use super::site::CallSite;

impl<'tcx> BodyResolver<'_, 'tcx> {
    /// The impls a slice function's bounds select at this call.
    pub(super) fn slice_impls(
        &mut self,
        function: SliceFunction,
        def_id: DefId,
        generic_args: GenericArgsRef<'tcx>,
        site: &CallSite<'tcx>,
        span: Span,
    ) -> Vec<Proof> {
        let element = generic_args.types().next();
        if matches!(function, SliceFunction::Concat | SliceFunction::Join) {
            let mut proofs = self
                .container_element(site.output)
                .map(|output| self.prove(StdTrait::Clone, output, &[], span))
                .into_iter()
                .collect::<Vec<_>>();
            if let Some(part) = element {
                let borrowed = self
                    .container_element(site.output)
                    .map(|output| Ty::new_slice(self.resolver.tcx, output))
                    .unwrap_or(self.resolver.tcx.types.str_);
                proofs.push(self.prove(StdTrait::View(ViewTrait::Borrow), part, &[borrowed], span));
            }
            return proofs;
        }
        // The key a function sorts or searches by is its second type argument.
        let key = generic_args.types().nth(1);
        let proved = match function {
            SliceFunction::Len
            | SliceFunction::SplitAtMut
            | SliceFunction::SplitAt
            | SliceFunction::IterMut
            | SliceFunction::SortBy
            | SliceFunction::SortUnstableBy
            | SliceFunction::SelectNthUnstableBy
            | SliceFunction::IsSortedBy
            | SliceFunction::BinarySearchBy
            | SliceFunction::PartitionPoint
            | SliceFunction::RotateLeft
            | SliceFunction::Windows
            | SliceFunction::Chunks
            | SliceFunction::Reverse
            | SliceFunction::Swap
            | SliceFunction::Last
            | SliceFunction::FirstMut
            | SliceFunction::LastMut
            | SliceFunction::SplitFirstMut
            | SliceFunction::SplitLastMut => None,
            // A position or a range of them is any `SliceIndex`, whose impl generic code is handed.
            SliceFunction::Get | SliceFunction::GetMut => {
                return self.call_proofs(def_id, generic_args, span);
            }
            SliceFunction::Fill | SliceFunction::Repeat | SliceFunction::CloneFromSlice => {
                element.map(|element| (StdTrait::Clone, element))
            }
            SliceFunction::BinarySearch => element.map(|element| (StdTrait::Ord, element)),
            SliceFunction::BinarySearchByKey => key.map(|key| (StdTrait::Ord, key)),
            // The sorts compare by `PartialOrd::lt`, and `is_sorted` by `le`.
            SliceFunction::Sort
            | SliceFunction::SortUnstable
            | SliceFunction::SelectNthUnstable
            | SliceFunction::IsSorted => element.map(|element| (StdTrait::PartialOrd, element)),
            SliceFunction::SortByKey
            | SliceFunction::SortUnstableByKey
            | SliceFunction::SortByCachedKey
            | SliceFunction::SelectNthUnstableByKey => key.map(|key| (StdTrait::PartialOrd, key)),
            SliceFunction::IsSortedByKey => generic_args
                .types()
                .nth(2)
                .map(|key| (StdTrait::PartialOrd, key)),
            SliceFunction::Contains | SliceFunction::StartsWith | SliceFunction::EndsWith => {
                element.map(|element| (StdTrait::PartialEq, element))
            }
            SliceFunction::Concat | SliceFunction::Join => None,
        };
        proved
            .map(|(trait_id, self_ty)| self.prove(trait_id, self_ty, &[], span))
            .into_iter()
            .collect()
    }
}
