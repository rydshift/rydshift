//! Iterator construction and adapters.

#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, PartialEq, Eq, Hash, Debug)]
#[cfg_attr(not(feature = "exhaustive"), non_exhaustive)]
pub enum IterFunction {
    RepeatN,
    IntoIter,
    Enumerate,
    Filter,
    Map,
    Sum,
    Rev,
    CollectVec,
    CollectOptionVec,
    CollectResultVec,
    CollectString,
    CollectOptionString,
    CollectResultString,
    CollectUnit,
    CollectOptionUnit,
    CollectResultUnit,
    /// A `proc_macro::TokenStream` collected of trees and of streams, whose helpers make room for
    /// the hint's lower bound and take each item.
    CollectTokenTrees,
    CollectTokenStreams,
    Count,
    Eq,
    Find,
    Copied,
    All,
    Inspect,
    Take,
    FilterMap,
    Zip,
    Chain,
    Skip,
    TakeWhile,
    SkipWhile,
    StepBy,
    Peekable,
    Peek,
    /// `Peekable::peek_mut`: a mutable reference to what it peeks at.
    PeekMut,
    Next,
    FlatMap,
    Flatten,
    Scan,
    Fold,
    TryFold,
    TryFoldOption,
    TryFoldResult,
    TryRfold,
    TryRfoldOption,
    TryRfoldResult,
    TryFind,
    TryFindOption,
    TryFindResult,
    TryReduce,
    TryReduceOption,
    TryReduceResult,
    Product,
    Min,
    Max,
    MinByKey,
    MaxBy,
    Position,
    Any,
    Last,
    Nth,
    Len,
    /// `ExactSizeIterator::is_empty`.
    IsEmpty,
    Unzip,
    Partition,
    PartitionInPlace,
    IsPartitioned,
    Cloned,
    MapWhile,
    Fuse,
    /// `fuse` of a `FusedIterator`, which is kept and asked again once it ends. Named by the
    /// resolver, from `Fuse`, never by a path.
    FuseFused,
    /// `flatten` and `flat_map` of a `FusedIterator`, whose fuse keeps it and asks it again
    /// once it ends. Named by the resolver, from `Flatten` and `FlatMap`, never by a path.
    FlattenFused,
    FlatMapFused,
    ByRef,
    Reduce,
    FindMap,
    Rposition,
    MinBy,
    MaxByKey,
    ForEach,
    SizeHint,
    NextBack,
    NthBack,
    Rfind,
    Rfold,
    Once,
    OnceWith,
    RepeatWith,
    Empty,
    FromFn,
    Successors,
    Repeat,
    Cycle,
    NextIf,
    NextIfEq,
    TryForEach,
    TryForEachOption,
    TryForEachResult,
    Ne,
    Cmp,
    PartialCmp,
    Lt,
    Le,
    Gt,
    Ge,
    IsSorted,
    IsSortedBy,
    IsSortedByKey,
}

impl IterFunction {
    /// The function as it is of an iterator that is `FusedIterator`: `fuse`, `flatten` and
    /// `flat_map` keep such a one once it ends. Any other function is itself.
    pub fn of_fused(self) -> Self {
        if self == Self::Fuse {
            Self::FuseFused
        } else if self == Self::Flatten {
            Self::FlattenFused
        } else if self == Self::FlatMap {
            Self::FlatMapFused
        } else {
            self
        }
    }

    /// Whether the function is `flatten` or `flat_map`.
    pub fn flattens(self) -> bool {
        matches!(
            self,
            Self::Flatten | Self::FlattenFused | Self::FlatMap | Self::FlatMapFused
        )
    }

    /// Whether the function is `flat_map`, which maps each item before it flattens it.
    pub fn maps_then_flattens(self) -> bool {
        matches!(self, Self::FlatMap | Self::FlatMapFused)
    }

    /// Whether the function holds an iterator through a fuse that keeps it once it ends.
    pub fn keeps_ended_source(self) -> bool {
        matches!(
            self,
            Self::FuseFused | Self::FlattenFused | Self::FlatMapFused
        )
    }

    /// Whether the function makes an iterator of what is none: its first argument, where it has
    /// one, is an item, a closure or an `Option`, never an iterator.
    pub fn makes_source(self) -> bool {
        matches!(
            self,
            Self::Once
                | Self::OnceWith
                | Self::RepeatWith
                | Self::Empty
                | Self::FromFn
                | Self::Successors
                | Self::Repeat
                | Self::RepeatN
        )
    }

    /// Whether the method takes a second `IntoIterator`, after the iterator it is called on.
    pub fn takes_other_iterator(self) -> bool {
        matches!(
            self,
            Self::Zip
                | Self::Chain
                | Self::Eq
                | Self::Ne
                | Self::Cmp
                | Self::PartialCmp
                | Self::Lt
                | Self::Le
                | Self::Gt
                | Self::Ge
        )
    }

    pub fn parse(path: &str) -> Option<Self> {
        Some(match path {
            "core::iter::sources::repeat_n::repeat_n" => Self::RepeatN,
            "core::iter::sources::once::once" => Self::Once,
            "core::iter::sources::once_with::once_with" => Self::OnceWith,
            "core::iter::sources::repeat_with::repeat_with" => Self::RepeatWith,
            "core::iter::sources::empty::empty" => Self::Empty,
            "core::iter::sources::from_fn::from_fn" => Self::FromFn,
            "core::iter::sources::successors::successors" => Self::Successors,
            "core::iter::sources::repeat::repeat" => Self::Repeat,
            "core::iter::traits::iterator::Iterator::cycle" => Self::Cycle,
            "core::iter::adapters::peekable::Peekable::next_if" => Self::NextIf,
            "core::iter::adapters::peekable::Peekable::next_if_eq" => Self::NextIfEq,
            "core::iter::traits::iterator::Iterator::try_for_each" => Self::TryForEach,
            "core::iter::traits::iterator::Iterator::ne" => Self::Ne,
            "core::iter::traits::iterator::Iterator::cmp" => Self::Cmp,
            "core::iter::traits::iterator::Iterator::partial_cmp" => Self::PartialCmp,
            "core::iter::traits::iterator::Iterator::lt" => Self::Lt,
            "core::iter::traits::iterator::Iterator::le" => Self::Le,
            "core::iter::traits::iterator::Iterator::gt" => Self::Gt,
            "core::iter::traits::iterator::Iterator::ge" => Self::Ge,
            "core::iter::traits::iterator::Iterator::is_sorted" => Self::IsSorted,
            "core::iter::traits::iterator::Iterator::is_sorted_by" => Self::IsSortedBy,
            "core::iter::traits::iterator::Iterator::is_sorted_by_key" => Self::IsSortedByKey,
            "core::iter::traits::collect::IntoIterator::into_iter" => Self::IntoIter,
            "core::iter::traits::iterator::Iterator::enumerate" => Self::Enumerate,
            "core::iter::traits::iterator::Iterator::filter" => Self::Filter,
            "core::iter::traits::iterator::Iterator::map" => Self::Map,
            "core::iter::traits::iterator::Iterator::sum" => Self::Sum,
            "core::iter::traits::iterator::Iterator::rev" => Self::Rev,
            "core::iter::traits::iterator::Iterator::collect" => Self::CollectVec,
            "core::iter::traits::iterator::Iterator::count" => Self::Count,
            "core::iter::traits::iterator::Iterator::eq" => Self::Eq,
            "core::iter::traits::iterator::Iterator::find" => Self::Find,
            "core::iter::traits::iterator::Iterator::copied" => Self::Copied,
            "core::iter::traits::iterator::Iterator::all" => Self::All,
            "core::iter::traits::iterator::Iterator::inspect" => Self::Inspect,
            "core::iter::traits::iterator::Iterator::take" => Self::Take,
            "core::iter::traits::iterator::Iterator::filter_map" => Self::FilterMap,
            "core::iter::traits::iterator::Iterator::zip" => Self::Zip,
            "core::iter::traits::iterator::Iterator::chain" => Self::Chain,
            "core::iter::traits::iterator::Iterator::skip" => Self::Skip,
            "core::iter::traits::iterator::Iterator::take_while" => Self::TakeWhile,
            "core::iter::traits::iterator::Iterator::skip_while" => Self::SkipWhile,
            "core::iter::traits::iterator::Iterator::step_by" => Self::StepBy,
            "core::iter::traits::iterator::Iterator::peekable" => Self::Peekable,
            "core::iter::adapters::peekable::Peekable::peek" => Self::Peek,
            "core::iter::adapters::peekable::Peekable::peek_mut" => Self::PeekMut,
            "core::iter::traits::iterator::Iterator::next" => Self::Next,
            "core::iter::traits::iterator::Iterator::flat_map" => Self::FlatMap,
            "core::iter::traits::iterator::Iterator::flatten" => Self::Flatten,
            "core::iter::traits::iterator::Iterator::scan" => Self::Scan,
            "core::iter::traits::iterator::Iterator::fold" => Self::Fold,
            "core::iter::traits::iterator::Iterator::try_fold" => Self::TryFold,
            "core::iter::traits::double_ended::DoubleEndedIterator::try_rfold" => Self::TryRfold,
            "core::iter::traits::iterator::Iterator::try_find" => Self::TryFind,
            "core::iter::traits::iterator::Iterator::try_reduce" => Self::TryReduce,
            "core::iter::traits::iterator::Iterator::product" => Self::Product,
            "core::iter::traits::iterator::Iterator::min" => Self::Min,
            "core::iter::traits::iterator::Iterator::max" => Self::Max,
            "core::iter::traits::iterator::Iterator::min_by_key" => Self::MinByKey,
            "core::iter::traits::iterator::Iterator::max_by" => Self::MaxBy,
            "core::iter::traits::iterator::Iterator::position" => Self::Position,
            "core::iter::traits::iterator::Iterator::any" => Self::Any,
            "core::iter::traits::iterator::Iterator::last" => Self::Last,
            "core::iter::traits::iterator::Iterator::nth" => Self::Nth,
            "core::iter::traits::exact_size::ExactSizeIterator::len" => Self::Len,
            "core::iter::traits::exact_size::ExactSizeIterator::is_empty" => Self::IsEmpty,
            "core::iter::traits::iterator::Iterator::unzip" => Self::Unzip,
            "core::iter::traits::iterator::Iterator::partition" => Self::Partition,
            "core::iter::traits::iterator::Iterator::partition_in_place" => Self::PartitionInPlace,
            "core::iter::traits::iterator::Iterator::is_partitioned" => Self::IsPartitioned,
            "core::iter::traits::iterator::Iterator::cloned" => Self::Cloned,
            "core::iter::traits::iterator::Iterator::map_while" => Self::MapWhile,
            "core::iter::traits::iterator::Iterator::fuse" => Self::Fuse,
            "core::iter::traits::iterator::Iterator::by_ref" => Self::ByRef,
            "core::iter::traits::iterator::Iterator::reduce" => Self::Reduce,
            "core::iter::traits::iterator::Iterator::find_map" => Self::FindMap,
            "core::iter::traits::iterator::Iterator::rposition" => Self::Rposition,
            "core::iter::traits::iterator::Iterator::min_by" => Self::MinBy,
            "core::iter::traits::iterator::Iterator::max_by_key" => Self::MaxByKey,
            "core::iter::traits::iterator::Iterator::for_each" => Self::ForEach,
            "core::iter::traits::iterator::Iterator::size_hint" => Self::SizeHint,
            "core::iter::traits::double_ended::DoubleEndedIterator::next_back" => Self::NextBack,
            "core::iter::traits::double_ended::DoubleEndedIterator::nth_back" => Self::NthBack,
            "core::iter::traits::double_ended::DoubleEndedIterator::rfind" => Self::Rfind,
            "core::iter::traits::double_ended::DoubleEndedIterator::rfold" => Self::Rfold,
            _ => return None,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::IterFunction;

    #[test]
    fn parses_iterator_functions() {
        assert_eq!(
            IterFunction::parse("core::iter::traits::collect::IntoIterator::into_iter"),
            Some(IterFunction::IntoIter)
        );
        assert_eq!(IterFunction::parse("core::iter::Iterator::unknown"), None);
    }
}
