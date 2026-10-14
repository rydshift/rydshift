//! Trait implementations required by iterator calls.

use rustc_middle::thir::ExprId;
use rustc_middle::ty::{GenericArgsRef, TyKind};
use rustc_span::{Span, sym};

use super::super::body::BodyResolver;
use crate::ir::call::Proof;
use crate::ir::std_item::StdTrait;
use crate::ir::std_item::iter::IterFunction;

impl<'tcx> BodyResolver<'_, 'tcx> {
    pub(super) fn iterator_impls(
        &mut self,
        function: IterFunction,
        generic_args: GenericArgsRef<'tcx>,
        id: ExprId,
        span: Span,
    ) -> Vec<Proof> {
        let mut impls = Vec::new();
        if matches!(function, IterFunction::RepeatN | IterFunction::Repeat)
            && let Some(element) = generic_args.types().next()
        {
            impls.push(self.prove(StdTrait::Clone, element, &[], span));
        }
        // What a method needs of the items it compares or copies.
        let of_items = match function {
            IterFunction::Eq | IterFunction::Ne | IterFunction::NextIfEq => {
                Some(StdTrait::PartialEq)
            }
            IterFunction::Cmp => Some(StdTrait::Ord),
            IterFunction::PartialCmp
            | IterFunction::Lt
            | IterFunction::Le
            | IterFunction::Gt
            | IterFunction::Ge
            | IterFunction::IsSorted => Some(StdTrait::PartialOrd),
            IterFunction::Cycle => Some(StdTrait::Clone),
            IterFunction::RepeatN
            | IterFunction::IntoIter
            | IterFunction::Enumerate
            | IterFunction::Filter
            | IterFunction::Map
            | IterFunction::Sum
            | IterFunction::Rev
            | IterFunction::CollectVec
            | IterFunction::CollectOptionVec
            | IterFunction::CollectResultVec
            | IterFunction::CollectString
            | IterFunction::Count
            | IterFunction::Find
            | IterFunction::Copied
            | IterFunction::All
            | IterFunction::Inspect
            | IterFunction::Take
            | IterFunction::FilterMap
            | IterFunction::Zip
            | IterFunction::Chain
            | IterFunction::Skip
            | IterFunction::TakeWhile
            | IterFunction::SkipWhile
            | IterFunction::StepBy
            | IterFunction::Peekable
            | IterFunction::Peek
            | IterFunction::Next
            | IterFunction::FlatMap
            | IterFunction::Flatten
            | IterFunction::Scan
            | IterFunction::Fold
            | IterFunction::TryFold
            | IterFunction::TryFoldOption
            | IterFunction::TryFoldResult
            | IterFunction::Product
            | IterFunction::Min
            | IterFunction::Max
            | IterFunction::MinByKey
            | IterFunction::MaxBy
            | IterFunction::Position
            | IterFunction::Any
            | IterFunction::Last
            | IterFunction::Nth
            | IterFunction::Len
            | IterFunction::Unzip
            | IterFunction::Partition
            | IterFunction::Cloned
            | IterFunction::MapWhile
            | IterFunction::Fuse
            | IterFunction::ByRef
            | IterFunction::Reduce
            | IterFunction::FindMap
            | IterFunction::Rposition
            | IterFunction::MinBy
            | IterFunction::MaxByKey
            | IterFunction::ForEach
            | IterFunction::SizeHint
            | IterFunction::NextBack
            | IterFunction::NthBack
            | IterFunction::Rfind
            | IterFunction::Rfold
            | IterFunction::Once
            | IterFunction::Empty
            | IterFunction::FromFn
            | IterFunction::Successors
            | IterFunction::Repeat
            | IterFunction::NextIf
            | IterFunction::TryForEach
            | IterFunction::TryForEachOption
            | IterFunction::TryForEachResult => None,
        };
        if let Some(needed) = of_items
            && let Some(element) = self.iterator_item_source_type(id)
        {
            impls.push(self.prove(needed, element, &[], span));
        }
        // What `flatten` flattens, and what `flat_map`'s closure gives, is proved
        // `IntoIterator` when it is an option or a result: the proof says which, since neither
        // is an iterator of what it holds without its `iter`.
        let flattened = if function == IterFunction::Flatten {
            self.iterator_item_source_type(id)
        } else if function == IterFunction::FlatMap {
            generic_args.types().nth(1)
        } else {
            None
        };
        if let Some(flattened) = flattened
            && let TyKind::Adt(adt, _) = flattened.peel_refs().kind()
            && [sym::Option, sym::Result]
                .into_iter()
                .any(|item| self.resolver.tcx.is_diagnostic_item(item, adt.did()))
        {
            impls.push(self.prove(StdTrait::IntoIterator, flattened, &[], span));
        }
        if function == IterFunction::Cloned
            && let Some(element) = self.iterator_item_source_type(id)
        {
            impls.push(self.prove(StdTrait::Clone, element.peel_refs(), &[], span));
        }
        if let Some(receiver) = self.call_argument_source_type(id) {
            let receiver = receiver.peel_refs();
            let proved = match receiver.kind() {
                TyKind::Param(_) => true,
                TyKind::Adt(definition, _) => self.resolver.is_user(definition.did()),
                _ => false,
            };
            if proved {
                impls.push(self.prove(StdTrait::Iterator, receiver, &[], span));
            }
        }
        let ordered = match function {
            IterFunction::Min | IterFunction::Max => self.iterator_item_source_type(id),
            IterFunction::MinByKey | IterFunction::MaxByKey => generic_args.types().nth(1),
            IterFunction::RepeatN
            | IterFunction::IntoIter
            | IterFunction::Enumerate
            | IterFunction::Filter
            | IterFunction::Map
            | IterFunction::Sum
            | IterFunction::Rev
            | IterFunction::CollectVec
            | IterFunction::CollectOptionVec
            | IterFunction::CollectResultVec
            | IterFunction::CollectString
            | IterFunction::Count
            | IterFunction::Eq
            | IterFunction::Find
            | IterFunction::Copied
            | IterFunction::All
            | IterFunction::Inspect
            | IterFunction::Take
            | IterFunction::FilterMap
            | IterFunction::Zip
            | IterFunction::Chain
            | IterFunction::Skip
            | IterFunction::TakeWhile
            | IterFunction::SkipWhile
            | IterFunction::StepBy
            | IterFunction::Peekable
            | IterFunction::Peek
            | IterFunction::Next
            | IterFunction::FlatMap
            | IterFunction::Flatten
            | IterFunction::Scan
            | IterFunction::Fold
            | IterFunction::TryFold
            | IterFunction::TryFoldOption
            | IterFunction::TryFoldResult
            | IterFunction::Product
            | IterFunction::MaxBy
            | IterFunction::Position
            | IterFunction::Any
            | IterFunction::Last
            | IterFunction::Nth
            | IterFunction::Len => None,
            IterFunction::Unzip
            | IterFunction::Partition
            | IterFunction::Cloned
            | IterFunction::MapWhile
            | IterFunction::Fuse
            | IterFunction::ByRef
            | IterFunction::Reduce
            | IterFunction::FindMap
            | IterFunction::Rposition
            | IterFunction::MinBy
            | IterFunction::ForEach
            | IterFunction::SizeHint
            | IterFunction::NextBack
            | IterFunction::NthBack
            | IterFunction::Rfind
            | IterFunction::Rfold
            | IterFunction::Once
            | IterFunction::Empty
            | IterFunction::FromFn
            | IterFunction::Successors
            | IterFunction::Repeat
            | IterFunction::Cycle
            | IterFunction::NextIf
            | IterFunction::NextIfEq
            | IterFunction::TryForEach
            | IterFunction::TryForEachOption
            | IterFunction::TryForEachResult
            | IterFunction::Ne
            | IterFunction::Cmp
            | IterFunction::PartialCmp
            | IterFunction::Lt
            | IterFunction::Le
            | IterFunction::Gt
            | IterFunction::Ge
            | IterFunction::IsSorted => None,
        };
        if let Some(ty) = ordered {
            impls.push(self.prove(StdTrait::Ord, ty, &[], span));
        }
        impls
    }
}
