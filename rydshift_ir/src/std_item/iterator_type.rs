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
    /// The runs a predicate splits a slice into, shared or mutable.
    SlicePieces,
    SlicePiecesMut,
    HashSetDifference,
    HashSetIntersection,
    HashSetUnion,
    HashSetSymmetricDifference,
    BTreeSetDifference,
    BTreeSetIntersection,
    BTreeSetUnion,
    BTreeSetSymmetricDifference,
    StrEscapeDebug,
    /// What `Read::bytes`, `BufRead::lines` and `BufRead::split` give of a reader.
    IoBytes,
    IoLines,
    IoSplit,
    /// What a vector's, a string's, a deque's or a heap's `drain` takes out of it.
    Draining(Drainer),
    /// Text's UTF-16 units, a `char`'s and text's default and Unicode escapes, what UTF-16 units
    /// decode to, a byte slice's ASCII escape and its UTF-8 chunks.
    EncodeUtf16,
    CharEscapeDefault,
    CharEscapeUnicode,
    StrEscapeDefault,
    StrEscapeUnicode,
    DecodeUtf16,
    EscapeAscii,
    Utf8Chunks,
    /// The runs of a slice whose neighbours a predicate joins, shared or mutable.
    ChunkBy,
    ChunkByMut,
    OnceWith,
    RepeatWith,
    /// A path's `Components`, its `Iter` of each component's text, and its `Ancestors`.
    PathComponents,
    PathIter,
    PathAncestors,
    /// The process's arguments and environment, as `String`s or as operating-system text, and
    /// the paths a variable lists.
    Args,
    ArgsOs,
    Vars,
    VarsOs,
    SplitPaths,
    /// The entries of a directory, each an `io::Result<DirEntry>`, in the order the system
    /// reads them.
    ReadDir,
}

/// What a `drain` takes its elements out of.
#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, PartialEq, Eq, Hash, Debug)]
#[cfg_attr(not(feature = "exhaustive"), non_exhaustive)]
pub enum Drainer {
    Vec,
    String,
    VecDeque,
    BinaryHeap,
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
    BTreeSet,
    HashSet,
    LinkedList,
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
    RChunks,
    RChunksExact,
    /// The windows `chunks_mut`, `chunks_exact_mut`, `rchunks_mut` and `rchunks_exact_mut` lend,
    /// each changed in place.
    ChunksMut,
    CharEscapeDebug,
    /// What an option, a result and a deque lend mutably, a map's pairs with their values lent
    /// mutably, its values, and a B-tree map's range of them.
    OptionMut,
    ResultMut,
    VecDequeMut,
    MapMut,
    MapValuesMut,
    BTreeMapRangeMut,
    /// What a list lends, and lends mutably.
    LinkedList,
    LinkedListMut,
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
            "alloc::collections::linked_list::IntoIter" => Self::Owning(Owner::LinkedList),
            "core::result::Iter" => Self::Borrowing(Lender::Result),
            "alloc::collections::vec_deque::iter::Iter" => Self::Borrowing(Lender::VecDeque),
            "alloc::collections::binary_heap::Iter" => Self::Borrowing(Lender::BinaryHeap),
            "alloc::collections::linked_list::Iter" => Self::Borrowing(Lender::LinkedList),
            "alloc::collections::btree::set::Iter" => Self::Borrowing(Lender::BTreeSet),
            "std::collections::hash::set::Iter" => Self::Borrowing(Lender::HashSet),
            "std::collections::hash::map::Drain" | "std::collections::hash::set::Drain" => {
                Self::HashDrain
            }
            "core::slice::iter::ChunksExact" => Self::Borrowing(Lender::ChunksExact),
            "core::slice::iter::RChunks" => Self::Borrowing(Lender::RChunks),
            "core::slice::iter::RChunksExact" => Self::Borrowing(Lender::RChunksExact),
            "core::slice::iter::ChunksMut"
            | "core::slice::iter::ChunksExactMut"
            | "core::slice::iter::RChunksMut"
            | "core::slice::iter::RChunksExactMut" => Self::Borrowing(Lender::ChunksMut),
            "core::slice::iter::Split"
            | "core::slice::iter::RSplit"
            | "core::slice::iter::SplitN"
            | "core::slice::iter::RSplitN"
            | "core::slice::iter::SplitInclusive" => Self::SlicePieces,
            "core::slice::iter::SplitMut"
            | "core::slice::iter::RSplitMut"
            | "core::slice::iter::SplitNMut"
            | "core::slice::iter::RSplitNMut"
            | "core::slice::iter::SplitInclusiveMut" => Self::SlicePiecesMut,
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
            "alloc::io::util::Bytes" => Self::IoBytes,
            "alloc::io::util::Lines" => Self::IoLines,
            "alloc::io::util::Split" => Self::IoSplit,
            "core::option::IterMut" => Self::Borrowing(Lender::OptionMut),
            "core::result::IterMut" => Self::Borrowing(Lender::ResultMut),
            "alloc::collections::vec_deque::iter_mut::IterMut" => {
                Self::Borrowing(Lender::VecDequeMut)
            }
            "alloc::collections::linked_list::IterMut" => Self::Borrowing(Lender::LinkedListMut),
            "alloc::collections::btree::map::IterMut" | "std::collections::hash::map::IterMut" => {
                Self::Borrowing(Lender::MapMut)
            }
            "alloc::collections::btree::map::ValuesMut"
            | "std::collections::hash::map::ValuesMut" => Self::Borrowing(Lender::MapValuesMut),
            "alloc::collections::btree::map::RangeMut" => Self::Borrowing(Lender::BTreeMapRangeMut),
            "alloc::collections::btree::set::IntoIter" => Self::Owning(Owner::BTreeSet),
            "std::collections::hash::set::IntoIter" => Self::Owning(Owner::HashSet),
            "alloc::vec::drain::Drain" => Self::Draining(Drainer::Vec),
            "alloc::string::Drain" => Self::Draining(Drainer::String),
            "alloc::collections::vec_deque::drain::Drain" => Self::Draining(Drainer::VecDeque),
            "alloc::collections::binary_heap::Drain" => Self::Draining(Drainer::BinaryHeap),
            "core::str::iter::EncodeUtf16" => Self::EncodeUtf16,
            "core::char::EscapeDefault" => Self::CharEscapeDefault,
            "core::char::EscapeUnicode" => Self::CharEscapeUnicode,
            "core::str::iter::EscapeDefault" => Self::StrEscapeDefault,
            "core::str::iter::EscapeUnicode" => Self::StrEscapeUnicode,
            "core::char::decode::DecodeUtf16" => Self::DecodeUtf16,
            "core::slice::ascii::EscapeAscii" => Self::EscapeAscii,
            "core::str::lossy::Utf8Chunks" => Self::Utf8Chunks,
            "std::path::Components" => Self::PathComponents,
            "std::path::Iter" => Self::PathIter,
            "std::path::Ancestors" => Self::PathAncestors,
            "std::env::Args" => Self::Args,
            "std::env::ArgsOs" => Self::ArgsOs,
            "std::env::Vars" => Self::Vars,
            "std::env::VarsOs" => Self::VarsOs,
            "std::env::SplitPaths" => Self::SplitPaths,
            "std::fs::ReadDir" => Self::ReadDir,
            "core::slice::iter::ChunkBy" => Self::ChunkBy,
            "core::slice::iter::ChunkByMut" => Self::ChunkByMut,
            "core::iter::sources::once_with::OnceWith" => Self::OnceWith,
            "core::iter::sources::repeat_with::RepeatWith" => Self::RepeatWith,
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
            | Self::SlicePieces
            | Self::SlicePiecesMut
            | Self::HashSetDifference
            | Self::HashSetIntersection
            | Self::HashSetUnion
            | Self::HashSetSymmetricDifference
            | Self::BTreeSetDifference
            | Self::BTreeSetIntersection
            | Self::BTreeSetUnion
            | Self::BTreeSetSymmetricDifference
            | Self::StrEscapeDebug
            | Self::Draining(_)
            | Self::EncodeUtf16
            | Self::CharEscapeDefault
            | Self::CharEscapeUnicode
            | Self::StrEscapeDefault
            | Self::StrEscapeUnicode
            | Self::DecodeUtf16
            | Self::EscapeAscii
            | Self::Utf8Chunks
            | Self::ChunkBy
            | Self::ChunkByMut
            | Self::OnceWith
            | Self::RepeatWith
            | Self::PathComponents
            | Self::PathIter
            | Self::PathAncestors
            | Self::Args
            | Self::ArgsOs
            | Self::Vars
            | Self::VarsOs
            | Self::SplitPaths
            | Self::ReadDir => NamedTypes::Item,
            Self::IoBytes | Self::IoLines | Self::IoSplit => NamedTypes::Held,
        }
    }

    /// How many of the iterator's own type arguments, from the first, a back end is given after
    /// its named types: the iterators it adapts, the callables it calls and the values a copy of
    /// it needs to make it again, as its type declares them. `Map<I, F>` gives `I` and `F`.
    pub fn held_arguments(self) -> usize {
        match self {
            Self::Take
            | Self::Skip
            | Self::StepBy
            | Self::Rev
            | Self::Enumerate
            | Self::Fuse
            | Self::Cycle
            | Self::Cloned
            | Self::Copied
            | Self::Flatten
            | Self::DecodeUtf16
            | Self::FromFn
            | Self::OnceWith
            | Self::RepeatWith
            // A tree's set operation compares by its elements' `Ord`, and holds them alone.
            | Self::BTreeSetDifference
            | Self::BTreeSetIntersection
            | Self::BTreeSetUnion
            | Self::BTreeSetSymmetricDifference => 1,
            Self::Chain
            | Self::Zip
            | Self::Map
            | Self::Filter
            | Self::FilterMap
            | Self::Inspect
            | Self::SkipWhile
            | Self::TakeWhile
            | Self::MapWhile
            | Self::Successors
            // A slice's runs: its elements, and the predicate that splits or joins them.
            | Self::SlicePieces
            | Self::SlicePiecesMut
            | Self::ChunkBy
            | Self::ChunkByMut
            // A hash set's set operation: its elements, and what builds the hasher it finds by.
            | Self::HashSetDifference
            | Self::HashSetIntersection
            | Self::HashSetUnion
            | Self::HashSetSymmetricDifference => 2,
            Self::Scan | Self::FlatMap => 3,
            Self::Empty
            | Self::Once
            | Self::Repeat
            | Self::RepeatN
            | Self::Owning(_)
            | Self::Borrowing(_)
            | Self::HashDrain
            | Self::BTreeSetRange
            // A search of text: `SplitAsciiWhitespace` has no pattern among its type's arguments.
            | Self::StrPieces
            | Self::StrEscapeDebug
            | Self::IoBytes
            | Self::IoLines
            | Self::IoSplit
            | Self::Draining(_)
            | Self::EncodeUtf16
            | Self::CharEscapeDefault
            | Self::CharEscapeUnicode
            | Self::StrEscapeDefault
            | Self::StrEscapeUnicode
            | Self::EscapeAscii
            | Self::Utf8Chunks
            | Self::PathComponents
            | Self::PathIter
            | Self::PathAncestors
            | Self::Args
            | Self::ArgsOs
            | Self::Vars
            | Self::VarsOs
            | Self::SplitPaths
            | Self::ReadDir => 0,
        }
    }

    /// Whether a back end is given, last of what names the iterator, the iterator a flattening
    /// adapter makes of each item, whose front and back it holds.
    pub fn names_inner(self) -> bool {
        matches!(self, Self::Flatten | Self::FlatMap)
    }

    /// How many types follow the item before what the iterator owns.
    pub fn naming_count(self) -> usize {
        self.named_types()
            .count()
            .saturating_add(self.held_arguments())
            .saturating_add(usize::from(self.names_inner()))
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
            Self::FromFn
            | Self::SlicePieces
            | Self::ChunkBy
            | Self::OnceWith
            | Self::RepeatWith => &[Callable],
            Self::DecodeUtf16 => &[Iterator],
            Self::Once | Self::Repeat | Self::RepeatN | Self::Owning(_) => &[Value],
            Self::Empty
            | Self::Borrowing(_)
            | Self::HashDrain
            | Self::BTreeSetRange
            | Self::StrPieces
            | Self::SlicePiecesMut
            | Self::HashSetDifference
            | Self::HashSetIntersection
            | Self::HashSetUnion
            | Self::HashSetSymmetricDifference
            | Self::BTreeSetDifference
            | Self::BTreeSetIntersection
            | Self::BTreeSetUnion
            | Self::BTreeSetSymmetricDifference
            | Self::StrEscapeDebug
            | Self::IoBytes
            | Self::IoLines
            | Self::IoSplit
            | Self::Draining(_)
            | Self::EncodeUtf16
            | Self::CharEscapeDefault
            | Self::CharEscapeUnicode
            | Self::StrEscapeDefault
            | Self::StrEscapeUnicode
            | Self::EscapeAscii
            | Self::Utf8Chunks
            | Self::ChunkByMut
            | Self::PathComponents
            | Self::PathIter
            | Self::PathAncestors
            | Self::Args
            | Self::ArgsOs
            | Self::Vars
            | Self::VarsOs
            | Self::SplitPaths
            | Self::ReadDir => &[],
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
    /// What it holds and steps through: the reader of `bytes`, `lines` and `split`.
    Held,
}

impl NamedTypes {
    /// How many types follow the item.
    pub fn count(self) -> usize {
        match self {
            Self::Item => 0,
            Self::Source | Self::Held => 1,
            Self::SourceAndOutput | Self::SourceAndState => 2,
        }
    }
}
