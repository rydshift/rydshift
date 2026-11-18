//! The provided methods of the iterator traits, which an impl may write its own of: what a call
//! through a bound reaches of an impl of the program's, as the toolchain declares them.

use crate::std_item::StdTrait;

mod reached;

/// A provided method of `Iterator`, `DoubleEndedIterator` or `ExactSizeIterator`.
#[derive(
    serde::Serialize, serde::Deserialize, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug,
)]
pub enum ProvidedMethod {
    SizeHint,
    Count,
    Last,
    AdvanceBy,
    Nth,
    StepBy,
    Chain,
    Zip,
    Intersperse,
    IntersperseWith,
    Map,
    ForEach,
    Filter,
    FilterMap,
    Enumerate,
    Peekable,
    SkipWhile,
    TakeWhile,
    MapWhile,
    Skip,
    Take,
    Scan,
    FlatMap,
    Flatten,
    Fuse,
    Inspect,
    ByRef,
    Collect,
    TryCollect,
    CollectInto,
    Partition,
    PartitionInPlace,
    IsPartitioned,
    TryFold,
    TryForEach,
    Fold,
    Reduce,
    TryReduce,
    All,
    Any,
    Find,
    FindMap,
    TryFind,
    Position,
    Rposition,
    Max,
    Min,
    MaxByKey,
    MaxBy,
    MinByKey,
    MinBy,
    Rev,
    Unzip,
    Copied,
    Cloned,
    Cycle,
    ArrayChunks,
    Sum,
    Product,
    Cmp,
    CmpBy,
    PartialCmp,
    PartialCmpBy,
    Eq,
    EqBy,
    Ne,
    Lt,
    Le,
    Gt,
    Ge,
    IsSorted,
    IsSortedBy,
    IsSortedByKey,
    AdvanceBackBy,
    NthBack,
    TryRfold,
    Rfold,
    Rfind,
    Len,
    IsEmpty,
}

impl ProvidedMethod {
    /// Every one, in the order the toolchain declares them.
    pub const ALL: [ProvidedMethod; 80] = [
        ProvidedMethod::SizeHint,
        ProvidedMethod::Count,
        ProvidedMethod::Last,
        ProvidedMethod::AdvanceBy,
        ProvidedMethod::Nth,
        ProvidedMethod::StepBy,
        ProvidedMethod::Chain,
        ProvidedMethod::Zip,
        ProvidedMethod::Intersperse,
        ProvidedMethod::IntersperseWith,
        ProvidedMethod::Map,
        ProvidedMethod::ForEach,
        ProvidedMethod::Filter,
        ProvidedMethod::FilterMap,
        ProvidedMethod::Enumerate,
        ProvidedMethod::Peekable,
        ProvidedMethod::SkipWhile,
        ProvidedMethod::TakeWhile,
        ProvidedMethod::MapWhile,
        ProvidedMethod::Skip,
        ProvidedMethod::Take,
        ProvidedMethod::Scan,
        ProvidedMethod::FlatMap,
        ProvidedMethod::Flatten,
        ProvidedMethod::Fuse,
        ProvidedMethod::Inspect,
        ProvidedMethod::ByRef,
        ProvidedMethod::Collect,
        ProvidedMethod::TryCollect,
        ProvidedMethod::CollectInto,
        ProvidedMethod::Partition,
        ProvidedMethod::PartitionInPlace,
        ProvidedMethod::IsPartitioned,
        ProvidedMethod::TryFold,
        ProvidedMethod::TryForEach,
        ProvidedMethod::Fold,
        ProvidedMethod::Reduce,
        ProvidedMethod::TryReduce,
        ProvidedMethod::All,
        ProvidedMethod::Any,
        ProvidedMethod::Find,
        ProvidedMethod::FindMap,
        ProvidedMethod::TryFind,
        ProvidedMethod::Position,
        ProvidedMethod::Rposition,
        ProvidedMethod::Max,
        ProvidedMethod::Min,
        ProvidedMethod::MaxByKey,
        ProvidedMethod::MaxBy,
        ProvidedMethod::MinByKey,
        ProvidedMethod::MinBy,
        ProvidedMethod::Rev,
        ProvidedMethod::Unzip,
        ProvidedMethod::Copied,
        ProvidedMethod::Cloned,
        ProvidedMethod::Cycle,
        ProvidedMethod::ArrayChunks,
        ProvidedMethod::Sum,
        ProvidedMethod::Product,
        ProvidedMethod::Cmp,
        ProvidedMethod::CmpBy,
        ProvidedMethod::PartialCmp,
        ProvidedMethod::PartialCmpBy,
        ProvidedMethod::Eq,
        ProvidedMethod::EqBy,
        ProvidedMethod::Ne,
        ProvidedMethod::Lt,
        ProvidedMethod::Le,
        ProvidedMethod::Gt,
        ProvidedMethod::Ge,
        ProvidedMethod::IsSorted,
        ProvidedMethod::IsSortedBy,
        ProvidedMethod::IsSortedByKey,
        ProvidedMethod::AdvanceBackBy,
        ProvidedMethod::NthBack,
        ProvidedMethod::TryRfold,
        ProvidedMethod::Rfold,
        ProvidedMethod::Rfind,
        ProvidedMethod::Len,
        ProvidedMethod::IsEmpty,
    ];

    /// The method's name in Rust.
    pub const fn rust_name(self) -> &'static str {
        match self {
            ProvidedMethod::SizeHint => "size_hint",
            ProvidedMethod::Count => "count",
            ProvidedMethod::Last => "last",
            ProvidedMethod::AdvanceBy => "advance_by",
            ProvidedMethod::Nth => "nth",
            ProvidedMethod::StepBy => "step_by",
            ProvidedMethod::Chain => "chain",
            ProvidedMethod::Zip => "zip",
            ProvidedMethod::Intersperse => "intersperse",
            ProvidedMethod::IntersperseWith => "intersperse_with",
            ProvidedMethod::Map => "map",
            ProvidedMethod::ForEach => "for_each",
            ProvidedMethod::Filter => "filter",
            ProvidedMethod::FilterMap => "filter_map",
            ProvidedMethod::Enumerate => "enumerate",
            ProvidedMethod::Peekable => "peekable",
            ProvidedMethod::SkipWhile => "skip_while",
            ProvidedMethod::TakeWhile => "take_while",
            ProvidedMethod::MapWhile => "map_while",
            ProvidedMethod::Skip => "skip",
            ProvidedMethod::Take => "take",
            ProvidedMethod::Scan => "scan",
            ProvidedMethod::FlatMap => "flat_map",
            ProvidedMethod::Flatten => "flatten",
            ProvidedMethod::Fuse => "fuse",
            ProvidedMethod::Inspect => "inspect",
            ProvidedMethod::ByRef => "by_ref",
            ProvidedMethod::Collect => "collect",
            ProvidedMethod::TryCollect => "try_collect",
            ProvidedMethod::CollectInto => "collect_into",
            ProvidedMethod::Partition => "partition",
            ProvidedMethod::PartitionInPlace => "partition_in_place",
            ProvidedMethod::IsPartitioned => "is_partitioned",
            ProvidedMethod::TryFold => "try_fold",
            ProvidedMethod::TryForEach => "try_for_each",
            ProvidedMethod::Fold => "fold",
            ProvidedMethod::Reduce => "reduce",
            ProvidedMethod::TryReduce => "try_reduce",
            ProvidedMethod::All => "all",
            ProvidedMethod::Any => "any",
            ProvidedMethod::Find => "find",
            ProvidedMethod::FindMap => "find_map",
            ProvidedMethod::TryFind => "try_find",
            ProvidedMethod::Position => "position",
            ProvidedMethod::Rposition => "rposition",
            ProvidedMethod::Max => "max",
            ProvidedMethod::Min => "min",
            ProvidedMethod::MaxByKey => "max_by_key",
            ProvidedMethod::MaxBy => "max_by",
            ProvidedMethod::MinByKey => "min_by_key",
            ProvidedMethod::MinBy => "min_by",
            ProvidedMethod::Rev => "rev",
            ProvidedMethod::Unzip => "unzip",
            ProvidedMethod::Copied => "copied",
            ProvidedMethod::Cloned => "cloned",
            ProvidedMethod::Cycle => "cycle",
            ProvidedMethod::ArrayChunks => "array_chunks",
            ProvidedMethod::Sum => "sum",
            ProvidedMethod::Product => "product",
            ProvidedMethod::Cmp => "cmp",
            ProvidedMethod::CmpBy => "cmp_by",
            ProvidedMethod::PartialCmp => "partial_cmp",
            ProvidedMethod::PartialCmpBy => "partial_cmp_by",
            ProvidedMethod::Eq => "eq",
            ProvidedMethod::EqBy => "eq_by",
            ProvidedMethod::Ne => "ne",
            ProvidedMethod::Lt => "lt",
            ProvidedMethod::Le => "le",
            ProvidedMethod::Gt => "gt",
            ProvidedMethod::Ge => "ge",
            ProvidedMethod::IsSorted => "is_sorted",
            ProvidedMethod::IsSortedBy => "is_sorted_by",
            ProvidedMethod::IsSortedByKey => "is_sorted_by_key",
            ProvidedMethod::AdvanceBackBy => "advance_back_by",
            ProvidedMethod::NthBack => "nth_back",
            ProvidedMethod::TryRfold => "try_rfold",
            ProvidedMethod::Rfold => "rfold",
            ProvidedMethod::Rfind => "rfind",
            ProvidedMethod::Len => "len",
            ProvidedMethod::IsEmpty => "is_empty",
        }
    }

    /// The trait that declares it.
    pub const fn trait_id(self) -> StdTrait {
        match self {
            ProvidedMethod::SizeHint
            | ProvidedMethod::Count
            | ProvidedMethod::Last
            | ProvidedMethod::AdvanceBy
            | ProvidedMethod::Nth
            | ProvidedMethod::StepBy
            | ProvidedMethod::Chain
            | ProvidedMethod::Zip
            | ProvidedMethod::Intersperse
            | ProvidedMethod::IntersperseWith
            | ProvidedMethod::Map
            | ProvidedMethod::ForEach
            | ProvidedMethod::Filter
            | ProvidedMethod::FilterMap
            | ProvidedMethod::Enumerate
            | ProvidedMethod::Peekable
            | ProvidedMethod::SkipWhile
            | ProvidedMethod::TakeWhile
            | ProvidedMethod::MapWhile
            | ProvidedMethod::Skip
            | ProvidedMethod::Take
            | ProvidedMethod::Scan
            | ProvidedMethod::FlatMap
            | ProvidedMethod::Flatten
            | ProvidedMethod::Fuse
            | ProvidedMethod::Inspect
            | ProvidedMethod::ByRef
            | ProvidedMethod::Collect
            | ProvidedMethod::TryCollect
            | ProvidedMethod::CollectInto
            | ProvidedMethod::Partition
            | ProvidedMethod::PartitionInPlace
            | ProvidedMethod::IsPartitioned
            | ProvidedMethod::TryFold
            | ProvidedMethod::TryForEach
            | ProvidedMethod::Fold
            | ProvidedMethod::Reduce
            | ProvidedMethod::TryReduce
            | ProvidedMethod::All
            | ProvidedMethod::Any
            | ProvidedMethod::Find
            | ProvidedMethod::FindMap
            | ProvidedMethod::TryFind
            | ProvidedMethod::Position
            | ProvidedMethod::Rposition
            | ProvidedMethod::Max
            | ProvidedMethod::Min
            | ProvidedMethod::MaxByKey
            | ProvidedMethod::MaxBy
            | ProvidedMethod::MinByKey
            | ProvidedMethod::MinBy
            | ProvidedMethod::Rev
            | ProvidedMethod::Unzip
            | ProvidedMethod::Copied
            | ProvidedMethod::Cloned
            | ProvidedMethod::Cycle
            | ProvidedMethod::ArrayChunks
            | ProvidedMethod::Sum
            | ProvidedMethod::Product
            | ProvidedMethod::Cmp
            | ProvidedMethod::CmpBy
            | ProvidedMethod::PartialCmp
            | ProvidedMethod::PartialCmpBy
            | ProvidedMethod::Eq
            | ProvidedMethod::EqBy
            | ProvidedMethod::Ne
            | ProvidedMethod::Lt
            | ProvidedMethod::Le
            | ProvidedMethod::Gt
            | ProvidedMethod::Ge
            | ProvidedMethod::IsSorted
            | ProvidedMethod::IsSortedBy
            | ProvidedMethod::IsSortedByKey => StdTrait::Iterator,
            ProvidedMethod::AdvanceBackBy
            | ProvidedMethod::NthBack
            | ProvidedMethod::TryRfold
            | ProvidedMethod::Rfold
            | ProvidedMethod::Rfind => StdTrait::DoubleEndedIterator,
            ProvidedMethod::Len | ProvidedMethod::IsEmpty => StdTrait::ExactSizeIterator,
        }
    }

    /// The provided methods of the same iterator Rust's default of this one calls, as the
    /// toolchain writes it: an impl's own of one of them is reached through this one's default.
    pub const fn calls(self) -> &'static [ProvidedMethod] {
        match self {
            ProvidedMethod::Count => &[ProvidedMethod::Fold],
            ProvidedMethod::Last => &[ProvidedMethod::Fold],
            ProvidedMethod::AdvanceBy => &[ProvidedMethod::TryFold],
            ProvidedMethod::Nth => &[ProvidedMethod::AdvanceBy],
            ProvidedMethod::ForEach => &[ProvidedMethod::Fold],
            ProvidedMethod::Collect => &[ProvidedMethod::SizeHint],
            ProvidedMethod::Partition => &[ProvidedMethod::Fold],
            ProvidedMethod::PartitionInPlace => &[ProvidedMethod::Find, ProvidedMethod::Rfind],
            ProvidedMethod::IsPartitioned => &[ProvidedMethod::All, ProvidedMethod::Any],
            ProvidedMethod::TryForEach => &[ProvidedMethod::TryFold],
            ProvidedMethod::Reduce => &[ProvidedMethod::Fold],
            ProvidedMethod::TryReduce => &[ProvidedMethod::TryFold],
            ProvidedMethod::All => &[ProvidedMethod::TryFold],
            ProvidedMethod::Any => &[ProvidedMethod::TryFold],
            ProvidedMethod::Find => &[ProvidedMethod::TryFold],
            ProvidedMethod::FindMap => &[ProvidedMethod::TryFold],
            ProvidedMethod::TryFind => &[ProvidedMethod::TryFold],
            ProvidedMethod::Position => &[ProvidedMethod::TryFold],
            ProvidedMethod::Rposition => &[ProvidedMethod::TryRfold, ProvidedMethod::Len],
            ProvidedMethod::Max => &[ProvidedMethod::Reduce],
            ProvidedMethod::Min => &[ProvidedMethod::Reduce],
            ProvidedMethod::MaxByKey => &[ProvidedMethod::Map],
            ProvidedMethod::MaxBy => &[ProvidedMethod::Reduce],
            ProvidedMethod::MinByKey => &[ProvidedMethod::Map],
            ProvidedMethod::MinBy => &[ProvidedMethod::Reduce],
            ProvidedMethod::Cmp => &[ProvidedMethod::CmpBy],
            ProvidedMethod::PartialCmp => &[ProvidedMethod::PartialCmpBy],
            ProvidedMethod::Eq => &[ProvidedMethod::EqBy],
            ProvidedMethod::Ne => &[ProvidedMethod::Eq],
            ProvidedMethod::Lt => &[ProvidedMethod::PartialCmp],
            ProvidedMethod::Le => &[ProvidedMethod::PartialCmp],
            ProvidedMethod::Gt => &[ProvidedMethod::PartialCmp],
            ProvidedMethod::Ge => &[ProvidedMethod::PartialCmp],
            ProvidedMethod::IsSorted => &[ProvidedMethod::IsSortedBy],
            ProvidedMethod::IsSortedBy => &[ProvidedMethod::All],
            ProvidedMethod::IsSortedByKey => &[ProvidedMethod::Map],
            ProvidedMethod::AdvanceBackBy => &[ProvidedMethod::TryRfold],
            ProvidedMethod::NthBack => &[ProvidedMethod::AdvanceBackBy],
            ProvidedMethod::Rfind => &[ProvidedMethod::TryRfold],
            ProvidedMethod::Len => &[ProvidedMethod::SizeHint],
            ProvidedMethod::IsEmpty => &[ProvidedMethod::Len],
            ProvidedMethod::SizeHint
            | ProvidedMethod::StepBy
            | ProvidedMethod::Chain
            | ProvidedMethod::Zip
            | ProvidedMethod::Intersperse
            | ProvidedMethod::IntersperseWith
            | ProvidedMethod::Map
            | ProvidedMethod::Filter
            | ProvidedMethod::FilterMap
            | ProvidedMethod::Enumerate
            | ProvidedMethod::Peekable
            | ProvidedMethod::SkipWhile
            | ProvidedMethod::TakeWhile
            | ProvidedMethod::MapWhile
            | ProvidedMethod::Skip
            | ProvidedMethod::Take
            | ProvidedMethod::Scan
            | ProvidedMethod::FlatMap
            | ProvidedMethod::Flatten
            | ProvidedMethod::Fuse
            | ProvidedMethod::Inspect
            | ProvidedMethod::ByRef
            | ProvidedMethod::TryCollect
            | ProvidedMethod::CollectInto
            | ProvidedMethod::TryFold
            | ProvidedMethod::Fold
            | ProvidedMethod::Rev
            | ProvidedMethod::Unzip
            | ProvidedMethod::Copied
            | ProvidedMethod::Cloned
            | ProvidedMethod::Cycle
            | ProvidedMethod::ArrayChunks
            | ProvidedMethod::Sum
            | ProvidedMethod::Product
            | ProvidedMethod::CmpBy
            | ProvidedMethod::PartialCmpBy
            | ProvidedMethod::EqBy
            | ProvidedMethod::TryRfold
            | ProvidedMethod::Rfold => &[],
        }
    }

    /// The provided method of `trait_id` named `name`.
    pub fn of(trait_id: StdTrait, name: &str) -> Option<ProvidedMethod> {
        ProvidedMethod::ALL
            .into_iter()
            .find(|method| method.trait_id() == trait_id && method.rust_name() == name)
    }
}

#[cfg(test)]
mod tests {
    use super::ProvidedMethod;
    use crate::std_item::StdTrait;

    #[test]
    fn a_provided_method_is_found_by_its_trait_and_name() {
        for method in ProvidedMethod::ALL {
            assert_eq!(
                ProvidedMethod::of(method.trait_id(), method.rust_name()),
                Some(method)
            );
        }
        assert_eq!(ProvidedMethod::of(StdTrait::Iterator, "next"), None);
        assert_eq!(ProvidedMethod::of(StdTrait::Iterator, "rfold"), None);
    }

    #[test]
    fn a_reached_site_is_where_the_default_calls_a_method_it_names() {
        for method in ProvidedMethod::ALL {
            for reached in ProvidedMethod::ALL {
                if method.reached_at(reached).is_some() {
                    assert!(method.calls().contains(&reached), "{method:?} {reached:?}");
                }
            }
        }
    }
}
