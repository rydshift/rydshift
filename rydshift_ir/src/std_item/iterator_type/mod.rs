//! The standard library's iterator types that have no `StdType` of their own: what each is,
//! which types a back end needs beside its item to name it, and what the bounds of its `Clone`
//! impl ask the clone of.

mod shapes;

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
    /// What a collection's `extract_if` takes out of it, as its closure picks them.
    Extracting(Extractor),
    /// Text's UTF-16 units, a `char`'s and text's default and Unicode escapes, what UTF-16 units
    /// decode to, a byte slice's ASCII escape and its UTF-8 chunks, and a byte's ASCII escape.
    EncodeUtf16,
    CharEscapeDefault,
    CharEscapeUnicode,
    StrEscapeDefault,
    StrEscapeUnicode,
    DecodeUtf16,
    EscapeAscii,
    Utf8Chunks,
    AsciiEscapeDefault,
    /// The bytes of a C string before its nul, as `CStr::bytes` steps them.
    CStrBytes,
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
    /// `process::CommandArgs` and `process::CommandEnvs`: a command's arguments, and the changes
    /// it makes to its child's environment.
    CommandArgs,
    CommandEnvs,
    Vars,
    VarsOs,
    SplitPaths,
    /// The entries of a directory, each an `io::Result<DirEntry>`, in the order the system
    /// reads them.
    ReadDir,
}

/// What an `extract_if` takes its elements out of.
#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, PartialEq, Eq, Hash, Debug)]
#[cfg_attr(not(feature = "exhaustive"), non_exhaustive)]
pub enum Extractor {
    Vec,
    LinkedList,
    HashMap,
    HashSet,
    BTreeMap,
    BTreeSet,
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
            "alloc::vec::extract_if::ExtractIf" => Self::Extracting(Extractor::Vec),
            "alloc::collections::linked_list::ExtractIf" => Self::Extracting(Extractor::LinkedList),
            "std::collections::hash::map::ExtractIf" => Self::Extracting(Extractor::HashMap),
            "std::collections::hash::set::ExtractIf" => Self::Extracting(Extractor::HashSet),
            "alloc::collections::btree::map::ExtractIf" => Self::Extracting(Extractor::BTreeMap),
            "alloc::collections::btree::set::ExtractIf" => Self::Extracting(Extractor::BTreeSet),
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
            "core::ascii::EscapeDefault" => Self::AsciiEscapeDefault,
            "core::str::lossy::Utf8Chunks" => Self::Utf8Chunks,
            "core::ffi::c_str::Bytes" => Self::CStrBytes,
            "std::path::Components" => Self::PathComponents,
            "std::path::Iter" => Self::PathIter,
            "std::path::Ancestors" => Self::PathAncestors,
            "std::env::Args" => Self::Args,
            "std::env::ArgsOs" => Self::ArgsOs,
            "std::process::CommandArgs" => Self::CommandArgs,
            "std::process::CommandEnvs" => Self::CommandEnvs,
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
    /// The element of what it points into, which its derived `Debug` names: the `c_char` of the
    /// C string `CStr::bytes` steps through, as the target defines it.
    Stepped,
}

impl NamedTypes {
    /// How many types follow the item.
    pub fn count(self) -> usize {
        match self {
            Self::Item => 0,
            Self::Source | Self::Held | Self::Stepped => 1,
            Self::SourceAndOutput | Self::SourceAndState => 2,
        }
    }
}
