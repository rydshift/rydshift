//! The records of the runtime's `IterDebug` namespace.

/// A record of the runtime's `IterDebug` namespace.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum IterDebugRecord {
    SliceIter,
    SliceIterMut,
    VecIntoIter,
    ArrayIntoIter,
    OptionIntoIter,
    OptionIter,
    Once,
    Empty,
    Bytes,
    Chars,
    CharIndices,
    Map,
    Filter,
    FilterMap,
    Rev,
    Inspect,
    Copied,
    Cloned,
    Enumerate,
    Take,
    Skip,
    TakeWhile,
    SkipWhile,
    StepBy,
    Fuse,
    Chain,
    Zip,
    OpaqueZip,
    AdaptiveZip,
    Peekable,
    Repeat,
    RepeatN,
    IoBytes,
    IoLines,
    IoSplit,
    SlicePieces,
    SliceWindows,
    MutWindows,
    StrPieces,
    /// A search of text whose pieces it gives where they lie.
    PlacedPieces,
    StrEscapeDebug,
    DequeIter,
    ListIter,
    ListIterMut,
    DequeIterMut,
    OptionIterMut,
    ResultIterMut,
    EntriesMut,
    ListedMut,
    SetIntoIter,
    VecDrain,
    StringDrain,
    DequeDrain,
    HeapDrain,
    CharEscapeDebug,
    Entries,
    Listed,
    HalfListed,
    HashDrainEntries,
    HashDrainListed,
    HashSetOperation,
    SetRange,
    ResultIter,
    ResultIntoIter,
    BTreeSetDifference,
    BTreeSetIntersection,
    BTreeSetUnion,
    BTreeSetSymmetricDifference,
    Cycle,
    MapWhile,
    Scan,
    FromFn,
    Successors,
    FlatMap,
    Flatten,
    CharEscapeDefault,
    CharEscapeUnicode,
    AsciiEscapeDefault,
    StrEscapeDefault,
    StrEscapeUnicode,
    EncodeUtf16,
    DecodeUtf16,
    Utf8Chunks,
    CStrBytes,
    CStrBytesUnsigned,
    EscapeAscii,
    ChunkBy,
    /// A vector's `extract_if`: what it kept, what it has left to ask about, and what is past it.
    ExtractIf,
    ListExtractIf,
    HashExtractIf,
    BTreeMapExtractIf,
    BTreeSetExtractIf,
    OnceWith,
    RepeatWith,
    /// The `Debug` of a program's iterator, as an adapter holding it writes it.
    Program,
    /// The `Debug` of a standard iterator the program holds as a mapping of the runtime's own.
    Crossed,
}

impl IterDebugRecord {
    /// Whether the record is handed the `Debug` of an iterator it adapts at `position` among
    /// the records it is made of.
    pub(crate) fn holds_iterator_at(self, position: usize) -> bool {
        match self {
            Self::Map
            | Self::Filter
            | Self::FilterMap
            | Self::Rev
            | Self::Inspect
            | Self::Copied
            | Self::Cloned
            | Self::Enumerate
            | Self::Take
            | Self::Skip
            | Self::TakeWhile
            | Self::SkipWhile
            | Self::StepBy
            | Self::Fuse
            | Self::Peekable
            | Self::Cycle
            | Self::MapWhile
            | Self::Scan => position == 0,
            Self::Chain | Self::Zip | Self::AdaptiveZip | Self::FlatMap | Self::Flatten => {
                position < 2
            }
            Self::SliceIter
            | Self::SliceIterMut
            | Self::VecIntoIter
            | Self::ArrayIntoIter
            | Self::OptionIntoIter
            | Self::OptionIter
            | Self::Once
            | Self::Empty
            | Self::Bytes
            | Self::Chars
            | Self::CharIndices
            | Self::OpaqueZip
            | Self::Repeat
            | Self::RepeatN
            | Self::IoBytes
            | Self::IoLines
            | Self::IoSplit
            | Self::SlicePieces
            | Self::SliceWindows
            | Self::MutWindows
            | Self::StrPieces
            | Self::PlacedPieces
            | Self::StrEscapeDebug
            | Self::DequeIter
            | Self::ListIter
            | Self::ListIterMut
            | Self::DequeIterMut
            | Self::OptionIterMut
            | Self::ResultIterMut
            | Self::EntriesMut
            | Self::ListedMut
            | Self::SetIntoIter
            | Self::VecDrain
            | Self::StringDrain
            | Self::DequeDrain
            | Self::HeapDrain
            | Self::CharEscapeDebug
            | Self::Entries
            | Self::Listed
            | Self::HalfListed
            | Self::HashDrainEntries
            | Self::HashDrainListed
            | Self::HashSetOperation
            | Self::SetRange
            | Self::ResultIter
            | Self::ResultIntoIter
            | Self::BTreeSetDifference
            | Self::BTreeSetIntersection
            | Self::BTreeSetUnion
            | Self::BTreeSetSymmetricDifference
            | Self::FromFn
            | Self::Successors
            | Self::CharEscapeDefault
            | Self::AsciiEscapeDefault
            | Self::CharEscapeUnicode
            | Self::StrEscapeDefault
            | Self::StrEscapeUnicode
            | Self::EncodeUtf16
            | Self::DecodeUtf16
            | Self::Utf8Chunks
            | Self::CStrBytes
            | Self::CStrBytesUnsigned
            | Self::EscapeAscii
            | Self::ChunkBy
            | Self::ExtractIf
            | Self::ListExtractIf
            | Self::HashExtractIf
            | Self::BTreeMapExtractIf
            | Self::BTreeSetExtractIf
            | Self::OnceWith
            | Self::RepeatWith
            | Self::Program
            | Self::Crossed => false,
        }
    }

    pub(super) const fn as_str(self) -> &'static str {
        match self {
            Self::SliceIter => "sliceIter",
            Self::SliceIterMut => "sliceIterMut",
            Self::VecIntoIter => "vecIntoIter",
            Self::ArrayIntoIter => "arrayIntoIter",
            Self::OptionIntoIter => "optionIntoIter",
            Self::OptionIter => "optionIter",
            Self::Once => "once",
            Self::Empty => "empty",
            Self::Bytes => "bytes",
            Self::Chars => "chars",
            Self::CharIndices => "charIndices",
            Self::Map => "map",
            Self::Filter => "filter",
            Self::FilterMap => "filterMap",
            Self::Rev => "rev",
            Self::Inspect => "inspect",
            Self::Copied => "copied",
            Self::Cloned => "cloned",
            Self::Enumerate => "enumerate",
            Self::Take => "take",
            Self::Skip => "skip",
            Self::TakeWhile => "takeWhile",
            Self::SkipWhile => "skipWhile",
            Self::StepBy => "stepBy",
            Self::Fuse => "fuse",
            Self::Chain => "chain",
            Self::Zip => "zip",
            Self::OpaqueZip => "opaqueZip",
            Self::AdaptiveZip => "adaptiveZip",
            Self::Peekable => "peekable",
            Self::Repeat => "repeat",
            Self::RepeatN => "repeatN",
            Self::IoBytes => "ioBytes",
            Self::IoLines => "ioLines",
            Self::IoSplit => "ioSplit",
            Self::SlicePieces => "slicePieces",
            Self::SliceWindows => "sliceWindows",
            Self::MutWindows => "mutWindows",
            Self::StrPieces => "strPieces",
            Self::PlacedPieces => "placedPieces",
            Self::StrEscapeDebug => "strEscapeDebug",
            Self::DequeIter => "dequeIter",
            Self::ListIter => "listIter",
            Self::ListIterMut => "listIterMut",
            Self::DequeIterMut => "dequeIterMut",
            Self::OptionIterMut => "optionIterMut",
            Self::ResultIterMut => "resultIterMut",
            Self::EntriesMut => "entriesMut",
            Self::ListedMut => "listedMut",
            Self::SetIntoIter => "setIntoIter",
            Self::VecDrain => "vecDrain",
            Self::StringDrain => "stringDrain",
            Self::DequeDrain => "dequeDrain",
            Self::HeapDrain => "heapDrain",
            Self::CharEscapeDebug => "charEscapeDebug",
            Self::Entries => "entries",
            Self::Listed => "listed",
            Self::HalfListed => "halfListed",
            Self::HashDrainEntries => "hashDrainEntries",
            Self::HashDrainListed => "hashDrainListed",
            Self::HashSetOperation => "hashSetOperation",
            Self::SetRange => "setRange",
            Self::ResultIter => "resultIter",
            Self::ResultIntoIter => "resultIntoIter",
            Self::BTreeSetDifference => "btreeSetDifference",
            Self::BTreeSetIntersection => "btreeSetIntersection",
            Self::BTreeSetUnion => "btreeSetUnion",
            Self::BTreeSetSymmetricDifference => "btreeSetSymmetricDifference",
            Self::Cycle => "cycle",
            Self::MapWhile => "mapWhile",
            Self::Scan => "scan",
            Self::FromFn => "fromFn",
            Self::Successors => "successors",
            Self::FlatMap => "flatMap",
            Self::Flatten => "flatten",
            Self::CharEscapeDefault => "charEscapeDefault",
            Self::AsciiEscapeDefault => "asciiEscapeDefault",
            Self::CharEscapeUnicode => "charEscapeUnicode",
            Self::StrEscapeDefault => "strEscapeDefault",
            Self::StrEscapeUnicode => "strEscapeUnicode",
            Self::EncodeUtf16 => "encodeUtf16",
            Self::DecodeUtf16 => "decodeUtf16",
            Self::Utf8Chunks => "utf8Chunks",
            Self::CStrBytes => "cStrBytes",
            Self::CStrBytesUnsigned => "cStrBytesUnsigned",
            Self::EscapeAscii => "escapeAscii",
            Self::ChunkBy => "chunkBy",
            Self::ExtractIf => "extractIf",
            Self::ListExtractIf => "listExtractIf",
            Self::HashExtractIf => "hashExtractIf",
            Self::BTreeMapExtractIf => "btreeMapExtractIf",
            Self::BTreeSetExtractIf => "btreeSetExtractIf",
            Self::OnceWith => "onceWith",
            Self::RepeatWith => "repeatWith",
            Self::Program => "program",
            Self::Crossed => "crossed",
        }
    }
}

impl IterDebugRecord {
    /// Whether the record is made of the record of the elements the iterator holds, generic at
    /// the element alone.
    pub(super) const fn of_element(self) -> bool {
        matches!(
            self,
            Self::SliceIter
                | Self::SliceIterMut
                | Self::VecIntoIter
                | Self::ArrayIntoIter
                | Self::OptionIntoIter
                | Self::OptionIter
                | Self::OptionIterMut
                | Self::Once
                | Self::Repeat
                | Self::RepeatN
        )
    }
}
