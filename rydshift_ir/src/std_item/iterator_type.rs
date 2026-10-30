//! The standard library's iterator types that have no `StdType` of their own: what each is,
//! which types a back end needs beside its item to name it, and what the bounds of its `Clone`
//! impl ask the clone of.

/// A standard iterator type.
#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, PartialEq, Eq, Hash, Debug)]
#[cfg_attr(not(feature = "exhaustive"), non_exhaustive)]
pub enum StdIterator {
    Chain,
    Cloned,
    Copied,
    Cycle,
    Enumerate,
    Filter,
    FilterMap,
    FlatMap,
    Flatten,
    Fuse,
    Inspect,
    Map,
    MapWhile,
    Rev,
    Scan,
    Skip,
    SkipWhile,
    StepBy,
    Take,
    TakeWhile,
    Zip,
    Empty,
    FromFn,
    Once,
    Repeat,
    RepeatN,
    Successors,
    /// What a vector, an array, an option, a result, a deque or a heap gives up by value.
    Owning(Owner),
    /// What a collection lends, element by element, in an order of its own.
    Borrowing(Lender),
    /// What a hash map's or a hash set's `drain` takes out of it, which it drops as it is
    /// dropped.
    HashDrain,
    /// A tree's range of a set, and the pieces a search of a string finds.
    BTreeSetRange,
    StrPieces,
    HashSetDifference,
    HashSetIntersection,
    HashSetUnion,
    HashSetSymmetricDifference,
    BTreeSetDifference,
    BTreeSetIntersection,
    BTreeSetUnion,
    BTreeSetSymmetricDifference,
    StrEscapeDebug,
}

/// What gives up its elements to an owning iterator.
#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, PartialEq, Eq, Hash, Debug)]
#[cfg_attr(not(feature = "exhaustive"), non_exhaustive)]
pub enum Owner {
    Vec,
    Array,
    Option,
    Result,
    VecDeque,
    BinaryHeap,
}

/// What lends its elements to a borrowing iterator.
#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, PartialEq, Eq, Hash, Debug)]
#[cfg_attr(not(feature = "exhaustive"), non_exhaustive)]
pub enum Lender {
    Result,
    VecDeque,
    BinaryHeap,
    BTreeSet,
    HashSet,
    ChunksExact,
    CharEscapeDebug,
}

/// What a part an iterator's `Clone` clones is.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[cfg_attr(not(feature = "exhaustive"), non_exhaustive)]
pub enum ClonePart {
    /// An iterator it adapts.
    Iterator,
    /// A closure or a function it calls.
    Callable,
    /// A value it holds.
    Value,
    /// A type it holds no value of: what a `flat_map` closure gives, of which it holds only
    /// the iterators made from it.
    Unheld,
}

impl StdIterator {
    /// The iterator type a definition path names.
    pub fn parse(path: &str) -> Option<Self> {
        Some(match path {
            "core::iter::adapters::chain::Chain" => Self::Chain,
            "core::iter::adapters::cloned::Cloned" => Self::Cloned,
            "core::iter::adapters::copied::Copied" => Self::Copied,
            "core::iter::adapters::cycle::Cycle" => Self::Cycle,
            "core::iter::adapters::enumerate::Enumerate" => Self::Enumerate,
            "core::iter::adapters::filter::Filter" => Self::Filter,
            "core::iter::adapters::filter_map::FilterMap" => Self::FilterMap,
            "core::iter::adapters::flatten::FlatMap" => Self::FlatMap,
            "core::iter::adapters::flatten::Flatten" => Self::Flatten,
            "core::iter::adapters::fuse::Fuse" => Self::Fuse,
            "core::iter::adapters::inspect::Inspect" => Self::Inspect,
            "core::iter::adapters::map::Map" => Self::Map,
            "core::iter::adapters::map_while::MapWhile" => Self::MapWhile,
            "core::iter::adapters::rev::Rev" => Self::Rev,
            "core::iter::adapters::scan::Scan" => Self::Scan,
            "core::iter::adapters::skip::Skip" => Self::Skip,
            "core::iter::adapters::skip_while::SkipWhile" => Self::SkipWhile,
            "core::iter::adapters::step_by::StepBy" => Self::StepBy,
            "core::iter::adapters::take::Take" => Self::Take,
            "core::iter::adapters::take_while::TakeWhile" => Self::TakeWhile,
            "core::iter::adapters::zip::Zip" => Self::Zip,
            "core::iter::sources::empty::Empty" => Self::Empty,
            "core::iter::sources::from_fn::FromFn" => Self::FromFn,
            "core::iter::sources::once::Once" => Self::Once,
            "core::iter::sources::repeat::Repeat" => Self::Repeat,
            "core::iter::sources::repeat_n::RepeatN" => Self::RepeatN,
            "core::iter::sources::successors::Successors" => Self::Successors,
            "alloc::vec::into_iter::IntoIter" => Self::Owning(Owner::Vec),
            "core::array::iter::IntoIter" => Self::Owning(Owner::Array),
            "core::option::IntoIter" => Self::Owning(Owner::Option),
            "core::result::IntoIter" => Self::Owning(Owner::Result),
            "alloc::collections::vec_deque::into_iter::IntoIter" => Self::Owning(Owner::VecDeque),
            "alloc::collections::binary_heap::IntoIter" => Self::Owning(Owner::BinaryHeap),
            "core::result::Iter" => Self::Borrowing(Lender::Result),
            "alloc::collections::vec_deque::iter::Iter" => Self::Borrowing(Lender::VecDeque),
            "alloc::collections::binary_heap::Iter" => Self::Borrowing(Lender::BinaryHeap),
            "alloc::collections::btree::set::Iter" => Self::Borrowing(Lender::BTreeSet),
            "std::collections::hash::set::Iter" => Self::Borrowing(Lender::HashSet),
            "std::collections::hash::map::Drain" | "std::collections::hash::set::Drain" => {
                Self::HashDrain
            }
            "core::slice::iter::ChunksExact" => Self::Borrowing(Lender::ChunksExact),
            "core::char::EscapeDebug" => Self::Borrowing(Lender::CharEscapeDebug),
            "alloc::collections::btree::set::Range" => Self::BTreeSetRange,
            "core::str::iter::SplitN"
            | "core::str::iter::RSplit"
            | "core::str::iter::RSplitN"
            | "core::str::iter::SplitTerminator"
            | "core::str::iter::RSplitTerminator"
            | "core::str::iter::SplitInclusive"
            | "core::str::iter::SplitAsciiWhitespace"
            | "core::str::iter::Matches"
            | "core::str::iter::RMatches"
            | "core::str::iter::MatchIndices"
            | "core::str::iter::RMatchIndices" => Self::StrPieces,
            "std::collections::hash::set::Difference" => Self::HashSetDifference,
            "std::collections::hash::set::Intersection" => Self::HashSetIntersection,
            "std::collections::hash::set::Union" => Self::HashSetUnion,
            "std::collections::hash::set::SymmetricDifference" => Self::HashSetSymmetricDifference,
            "alloc::collections::btree::set::Difference" => Self::BTreeSetDifference,
            "alloc::collections::btree::set::Intersection" => Self::BTreeSetIntersection,
            "alloc::collections::btree::set::Union" => Self::BTreeSetUnion,
            "alloc::collections::btree::set::SymmetricDifference" => {
                Self::BTreeSetSymmetricDifference
            }
            "core::str::iter::EscapeDebug" => Self::StrEscapeDebug,
            _ => return None,
        })
    }

    /// The types a back end is given beside the item to name the iterator, after the item:
    /// what the iterator it adapts gives, what its closure gives, and what a scan keeps.
    pub fn named_types(self) -> NamedTypes {
        match self {
            Self::Map | Self::FilterMap | Self::MapWhile | Self::Flatten => NamedTypes::Source,
            Self::FlatMap => NamedTypes::SourceAndOutput,
            Self::Scan => NamedTypes::SourceAndState,
            Self::Chain
            | Self::Cloned
            | Self::Copied
            | Self::Cycle
            | Self::Enumerate
            | Self::Filter
            | Self::Fuse
            | Self::Inspect
            | Self::Rev
            | Self::Skip
            | Self::SkipWhile
            | Self::StepBy
            | Self::Take
            | Self::TakeWhile
            | Self::Zip
            | Self::Empty
            | Self::FromFn
            | Self::Once
            | Self::Repeat
            | Self::RepeatN
            | Self::Successors
            | Self::Owning(_)
            | Self::Borrowing(_)
            | Self::HashDrain
            | Self::BTreeSetRange
            | Self::StrPieces
            | Self::HashSetDifference
            | Self::HashSetIntersection
            | Self::HashSetUnion
            | Self::HashSetSymmetricDifference
            | Self::BTreeSetDifference
            | Self::BTreeSetIntersection
            | Self::BTreeSetUnion
            | Self::BTreeSetSymmetricDifference
            | Self::StrEscapeDebug => NamedTypes::Item,
        }
    }

    /// What each bound of `Clone` of the standard library's impl clones, in the order the impl
    /// lists them: `Map<I, F>` derives its `Clone`, so `I: Clone, F: Clone`.
    pub fn clone_parts(self) -> &'static [ClonePart] {
        use ClonePart::{Callable, Iterator, Unheld, Value};
        match self {
            Self::Map | Self::Filter | Self::FilterMap | Self::MapWhile => &[Iterator, Callable],
            Self::Inspect | Self::SkipWhile | Self::TakeWhile => &[Iterator, Callable],
            Self::Chain | Self::Zip | Self::Flatten => &[Iterator, Iterator],
            Self::FlatMap => &[Iterator, Callable, Unheld, Iterator],
            Self::Scan => &[Iterator, Value, Callable],
            Self::Cloned
            | Self::Copied
            | Self::Cycle
            | Self::Enumerate
            | Self::Fuse
            | Self::Rev
            | Self::Skip
            | Self::StepBy
            | Self::Take => &[Iterator],
            Self::Successors => &[Value, Callable],
            Self::FromFn => &[Callable],
            Self::Once | Self::Repeat | Self::RepeatN | Self::Owning(_) => &[Value],
            Self::Empty
            | Self::Borrowing(_)
            | Self::HashDrain
            | Self::BTreeSetRange
            | Self::StrPieces
            | Self::HashSetDifference
            | Self::HashSetIntersection
            | Self::HashSetUnion
            | Self::HashSetSymmetricDifference
            | Self::BTreeSetDifference
            | Self::BTreeSetIntersection
            | Self::BTreeSetUnion
            | Self::BTreeSetSymmetricDifference
            | Self::StrEscapeDebug => &[],
        }
    }
}

/// Which types follow the item in a standard iterator's type, before what it owns.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[cfg_attr(not(feature = "exhaustive"), non_exhaustive)]
pub enum NamedTypes {
    Item,
    /// What the iterator it adapts gives.
    Source,
    /// What the iterator it adapts gives, and what its closure gives for each.
    SourceAndOutput,
    /// What the iterator it adapts gives, and the state a scan keeps.
    SourceAndState,
}

impl NamedTypes {
    /// How many types follow the item.
    pub fn count(self) -> usize {
        match self {
            Self::Item => 0,
            Self::Source => 1,
            Self::SourceAndOutput | Self::SourceAndState => 2,
        }
    }
}
