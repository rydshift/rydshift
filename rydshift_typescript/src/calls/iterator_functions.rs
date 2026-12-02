//! What each iterator function of the standard library is to the runtime: the function it
//! calls, and what that function takes and drops.

use rydshift_ir::std_item::iter::IterFunction;

use super::super::runtime::iterator::IterMethod;

/// The runtime member a function is: of an iterator, or of `Iter` itself for a source. None
/// for a conversion that leaves the iterator as it is, and for a `try_` method whose residual
/// was not resolved.
pub(super) fn iter_method(function: IterFunction) -> Option<IterMethod> {
    Some(match function {
        IterFunction::IntoIter
        | IterFunction::TryFold
        | IterFunction::TryForEach
        | IterFunction::TryRfold
        | IterFunction::TryFind
        | IterFunction::TryReduce => return None,
        IterFunction::RepeatN => IterMethod::RepeatN,
        IterFunction::Repeat => IterMethod::Repeat,
        IterFunction::Once => IterMethod::Once,
        IterFunction::Empty => IterMethod::Empty,
        IterFunction::FromFn => IterMethod::FromFn,
        IterFunction::OnceWith => IterMethod::OnceWith,
        IterFunction::RepeatWith => IterMethod::RepeatWith,
        IterFunction::Successors => IterMethod::Successors,
        IterFunction::Enumerate => IterMethod::Enumerate,
        IterFunction::Filter => IterMethod::Filter,
        IterFunction::Map => IterMethod::Map,
        IterFunction::Sum => IterMethod::Sum,
        IterFunction::Rev => IterMethod::Rev,
        IterFunction::CollectVec => IterMethod::CollectVec,
        IterFunction::CollectOptionVec => IterMethod::CollectOptionVec,
        IterFunction::CollectResultVec => IterMethod::CollectResultVec,
        IterFunction::CollectString => IterMethod::CollectString,
        IterFunction::CollectOptionString => IterMethod::CollectOptionString,
        IterFunction::CollectResultString => IterMethod::CollectResultString,
        IterFunction::CollectUnit => IterMethod::CollectUnit,
        IterFunction::CollectOptionUnit => IterMethod::CollectOptionUnit,
        IterFunction::CollectResultUnit => IterMethod::CollectResultUnit,
        IterFunction::CollectTokenTrees => IterMethod::CollectTokenTrees,
        IterFunction::CollectTokenStreams => IterMethod::CollectTokenStreams,
        IterFunction::Count => IterMethod::Count,
        IterFunction::Eq => IterMethod::Eq,
        IterFunction::Find => IterMethod::Find,
        IterFunction::Copied => IterMethod::Copied,
        IterFunction::All => IterMethod::All,
        IterFunction::Inspect => IterMethod::Inspect,
        IterFunction::Take => IterMethod::Take,
        IterFunction::FilterMap => IterMethod::FilterMap,
        IterFunction::Zip => IterMethod::Zip,
        IterFunction::Chain => IterMethod::Chain,
        IterFunction::Skip => IterMethod::Skip,
        IterFunction::TakeWhile => IterMethod::TakeWhile,
        IterFunction::SkipWhile => IterMethod::SkipWhile,
        IterFunction::StepBy => IterMethod::StepBy,
        IterFunction::Peekable => IterMethod::Peekable,
        IterFunction::Peek => IterMethod::Peek,
        IterFunction::PeekMut => IterMethod::PeekMut,
        IterFunction::Next => IterMethod::Next,
        IterFunction::FlatMap | IterFunction::FlatMapFused => IterMethod::FlatMap,
        IterFunction::Flatten | IterFunction::FlattenFused => IterMethod::Flatten,
        IterFunction::Scan => IterMethod::Scan,
        IterFunction::Fold => IterMethod::Fold,
        IterFunction::TryFoldOption => IterMethod::TryFoldOption,
        IterFunction::TryFoldResult => IterMethod::TryFoldResult,
        IterFunction::TryRfoldOption => IterMethod::TryRfoldOption,
        IterFunction::TryRfoldResult => IterMethod::TryRfoldResult,
        IterFunction::TryFindOption => IterMethod::TryFindOption,
        IterFunction::TryFindResult => IterMethod::TryFindResult,
        IterFunction::TryReduceOption => IterMethod::TryReduceOption,
        IterFunction::TryReduceResult => IterMethod::TryReduceResult,
        IterFunction::Product => IterMethod::Product,
        IterFunction::Min => IterMethod::Min,
        IterFunction::Max => IterMethod::Max,
        IterFunction::MinByKey => IterMethod::MinByKey,
        IterFunction::MaxBy => IterMethod::MaxBy,
        IterFunction::Position => IterMethod::Position,
        IterFunction::Any => IterMethod::Any,
        IterFunction::Last => IterMethod::Last,
        IterFunction::Nth => IterMethod::Nth,
        IterFunction::Len => IterMethod::Len,
        IterFunction::IsEmpty => IterMethod::IsEmpty,
        IterFunction::Unzip => IterMethod::Unzip,
        IterFunction::Partition => IterMethod::Partition,
        IterFunction::PartitionInPlace => IterMethod::PartitionInPlace,
        IterFunction::IsPartitioned => IterMethod::IsPartitioned,
        IterFunction::Cloned => IterMethod::Cloned,
        IterFunction::MapWhile => IterMethod::MapWhile,
        IterFunction::Fuse => IterMethod::Fuse,
        IterFunction::FuseFused => IterMethod::FuseFused,
        IterFunction::ByRef => IterMethod::ByRef,
        IterFunction::Reduce => IterMethod::Reduce,
        IterFunction::FindMap => IterMethod::FindMap,
        IterFunction::Rposition => IterMethod::Rposition,
        IterFunction::MinBy => IterMethod::MinBy,
        IterFunction::MaxByKey => IterMethod::MaxByKey,
        IterFunction::ForEach => IterMethod::ForEach,
        IterFunction::SizeHint => IterMethod::SizeHint,
        IterFunction::NextBack => IterMethod::NextBack,
        IterFunction::NthBack => IterMethod::NthBack,
        IterFunction::Rfind => IterMethod::Rfind,
        IterFunction::Rfold => IterMethod::Rfold,
        IterFunction::Cycle => IterMethod::Cycle,
        IterFunction::NextIf => IterMethod::NextIf,
        IterFunction::NextIfEq => IterMethod::NextIfEq,
        IterFunction::TryForEachOption => IterMethod::TryForEachOption,
        IterFunction::TryForEachResult => IterMethod::TryForEachResult,
        IterFunction::Ne => IterMethod::Ne,
        IterFunction::Cmp => IterMethod::Cmp,
        IterFunction::PartialCmp => IterMethod::PartialCmp,
        IterFunction::Lt => IterMethod::PartialLt,
        IterFunction::Le => IterMethod::PartialLe,
        IterFunction::Gt => IterMethod::PartialGt,
        IterFunction::Ge => IterMethod::PartialGe,
        IterFunction::IsSorted => IterMethod::IsSorted,
        IterFunction::IsSortedBy => IterMethod::IsSortedBy,
        IterFunction::IsSortedByKey => IterMethod::IsSortedByKey,
    })
}

/// Whether the function makes an iterator from values, where every other one works on an
/// iterator.
pub(super) fn is_source(function: IterFunction) -> bool {
    matches!(
        function,
        IterFunction::RepeatN
            | IterFunction::Repeat
            | IterFunction::Once
            | IterFunction::Empty
            | IterFunction::FromFn
            | IterFunction::OnceWith
            | IterFunction::RepeatWith
            | IterFunction::Successors
    )
}

/// Whether the runtime is handed the drop glue of the items this function drops.
pub(crate) fn hands_item_glue(function: IterFunction) -> bool {
    matches!(
        function,
        IterFunction::Filter
            | IterFunction::Count
            | IterFunction::Find
            | IterFunction::Skip
            | IterFunction::TakeWhile
            | IterFunction::SkipWhile
            | IterFunction::StepBy
            | IterFunction::Min
            | IterFunction::Max
            | IterFunction::MinBy
            | IterFunction::MinByKey
            | IterFunction::MaxBy
            | IterFunction::MaxByKey
            | IterFunction::Last
            | IterFunction::Nth
            | IterFunction::NthBack
            | IterFunction::Rfind
            | IterFunction::IsSorted
            | IterFunction::IsSortedBy
            | IterFunction::CollectVec
            | IterFunction::CollectOptionVec
            | IterFunction::CollectResultVec
            | IterFunction::Partition
    ) || compares_iterators(function)
}

/// Whether the function walks two iterators side by side and consumes the items of both.
pub(super) fn compares_iterators(function: IterFunction) -> bool {
    matches!(
        function,
        IterFunction::Eq
            | IterFunction::Ne
            | IterFunction::Cmp
            | IterFunction::PartialCmp
            | IterFunction::Lt
            | IterFunction::Le
            | IterFunction::Gt
            | IterFunction::Ge
    )
}

/// Whether the method takes its iterator by value, and so drops it when it is done.
pub(super) fn consumes_iterator(function: IterFunction) -> bool {
    !matches!(
        function,
        IterFunction::Next
            | IterFunction::NextBack
            | IterFunction::Nth
            | IterFunction::NthBack
            | IterFunction::Find
            | IterFunction::Rfind
            | IterFunction::FindMap
            | IterFunction::All
            | IterFunction::Any
            | IterFunction::Position
            | IterFunction::Rposition
            | IterFunction::TryFold
            | IterFunction::TryFoldOption
            | IterFunction::TryFoldResult
            | IterFunction::TryRfold
            | IterFunction::TryRfoldOption
            | IterFunction::TryRfoldResult
            | IterFunction::TryFind
            | IterFunction::TryFindOption
            | IterFunction::TryFindResult
            | IterFunction::TryReduce
            | IterFunction::TryReduceOption
            | IterFunction::TryReduceResult
            | IterFunction::Peek
            | IterFunction::PeekMut
            | IterFunction::SizeHint
            | IterFunction::Len
            | IterFunction::ByRef
            | IterFunction::IntoIter
            | IterFunction::RepeatN
            | IterFunction::NextIf
            | IterFunction::NextIfEq
            | IterFunction::TryForEach
            | IterFunction::TryForEachOption
            | IterFunction::TryForEachResult
    )
}
