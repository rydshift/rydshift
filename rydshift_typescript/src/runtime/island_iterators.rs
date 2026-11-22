//! The members of the runtime's `Island` namespace that copy an iterator or a closure a worker's
//! message holds: the codecs of the adapters and sources an `Items` may be made by, the runtime's
//! functions of its own those codecs are handed, and what marks and registers a closure.

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum IslandIterator {
    /// `Chain<A, B>`, each half by the codec of its own sources.
    Chained,
    /// What calls a function of the program's.
    Filtered,
    Inspected,
    TakenWhile,
    SkippedWhile,
    Mapped,
    FilterMapped,
    MappedWhile,
    Scanned,
    /// How a scan lends its state: as its value, or as a reference to it.
    ScanValue,
    ScanReference,
    Flattened,
    FlatMapped,
    /// What an item that is iterable becomes as `flatten` makes it.
    IterableItself,
    FromFn,
    Successors,
    OnceWith,
    RepeatWith,
    /// An iterator of the program's, one generic code is handed the codec of, and a map's half.
    ProgramIter,
    HandedIter,
    MapHalfIter,
    /// A codec that writes nothing and reads a function of the runtime's own.
    Fixed,
    EncodedUtf16,
    DecodedUtf16,
    Utf8Chunks,
    CStrBytes,
    ChunkBy,
    SliceWindows,
    SlicePieces,
    /// The set operations of a tree and of a hash set.
    BtreeDifference,
    BtreeIntersection,
    BtreeUnion,
    BtreeSymmetricDifference,
    HashSetOperation,
    /// The iterators of operating-system text.
    PathComponents,
    PathIter,
    PathAncestors,
    SplitPaths,
    Args,
    ArgsOs,
    Vars,
    VarsOs,
    /// A reader's iterators.
    ReaderBytes,
    ReaderLines,
    ReaderSplit,
    /// What text's and a byte slice's escapes make each character or byte into.
    EscapeCharDefault,
    EscapeCharUnicode,
    EscapeCharDebug,
    EscapeByte,
    /// The record of `Clone` of a function of the runtime's own, which a clone shares.
    CloneShared,
    /// What marks a closure its module's function made with the key and what it was handed,
    /// and what registers that function under the key.
    ClosureMade,
    RegisterClosure,
}

impl IslandIterator {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Chained => "chained",
            Self::Filtered => "filtered",
            Self::Inspected => "inspected",
            Self::TakenWhile => "takenWhile",
            Self::SkippedWhile => "skippedWhile",
            Self::Mapped => "mapped",
            Self::FilterMapped => "filterMapped",
            Self::MappedWhile => "mappedWhile",
            Self::Scanned => "scanned",
            Self::ScanValue => "scanValue",
            Self::ScanReference => "scanReference",
            Self::Flattened => "flattened",
            Self::FlatMapped => "flatMapped",
            Self::IterableItself => "iterableItself",
            Self::FromFn => "fromFn",
            Self::Successors => "successors",
            Self::OnceWith => "onceWith",
            Self::RepeatWith => "repeatWith",
            Self::ProgramIter => "programIter",
            Self::HandedIter => "handedIter",
            Self::MapHalfIter => "mapHalfIter",
            Self::Fixed => "fixed",
            Self::EncodedUtf16 => "encodedUtf16",
            Self::DecodedUtf16 => "decodedUtf16",
            Self::Utf8Chunks => "utf8Chunks",
            Self::CStrBytes => "cStrBytes",
            Self::ChunkBy => "chunkBy",
            Self::SliceWindows => "sliceWindows",
            Self::SlicePieces => "slicePieces",
            Self::BtreeDifference => "btreeDifference",
            Self::BtreeIntersection => "btreeIntersection",
            Self::BtreeUnion => "btreeUnion",
            Self::BtreeSymmetricDifference => "btreeSymmetricDifference",
            Self::HashSetOperation => "hashSetOperation",
            Self::PathComponents => "pathComponents",
            Self::PathIter => "pathIter",
            Self::PathAncestors => "pathAncestors",
            Self::SplitPaths => "splitPaths",
            Self::Args => "args",
            Self::ArgsOs => "argsOs",
            Self::Vars => "vars",
            Self::VarsOs => "varsOs",
            Self::ReaderBytes => "readerBytes",
            Self::ReaderLines => "readerLines",
            Self::ReaderSplit => "readerSplit",
            Self::EscapeCharDefault => "escapeCharDefault",
            Self::EscapeCharUnicode => "escapeCharUnicode",
            Self::EscapeCharDebug => "escapeCharDebug",
            Self::EscapeByte => "escapeByte",
            Self::CloneShared => "cloneShared",
            Self::ClosureMade => "closureMade",
            Self::RegisterClosure => "registerClosure",
        }
    }
}
