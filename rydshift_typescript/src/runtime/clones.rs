//! The runtime's records of `Clone` of what it holds as functions and iterators of its own,
//! each a function of the namespace of what it clones.

use super::RuntimeValue;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum CloneFunction {
    Array,
    VecArray,
    RustArray,
    OptionArray,
    VecDequeArray,
    Uncounted,
    Text,
    StrPieces,
    StrMatchIndices,
    StrMatchIndicesWide,
    CrossedMatchIndices,
    PlacedPieces,
    PlacedIndices,
    PlacedIndicesWide,
    CrossedPlacedIndices,
    CrossedText,
    CrossedEnumerate,
    Record,
    Map,
    Filter,
    FilterMap,
    Enumerate,
    Zip,
    Chain,
    Take,
    Skip,
    TakeWhile,
    SkipWhile,
    MapWhile,
    StepBy,
    Rev,
    FlatMap,
    Flatten,
    Scan,
    Inspect,
    Fuse,
    Cycle,
    Peekable,
    Successors,
    FromFn,
    Repeat,
    RepeatN,
    Copied,
    HashSetDifference,
    HashSetUnion,
    HashSetSymmetricDifference,
    BTreeSetDifference,
    BTreeSetIntersection,
    BTreeSetUnion,
    BTreeSetSymmetricDifference,
    /// Text's escapes, each character's in turn.
    TextEscape,
    EncodeUtf16,
    DecodeUtf16,
    EscapeAscii,
    Utf8Chunks,
    /// The bytes of a C string, a record of its namespace.
    CStrBytes,
    /// The runs a predicate cuts a slice into, which clones the predicate.
    SlicePieces,
    /// The runs whose neighbours a predicate joins, which clones the predicate.
    ChunkBy,
    OnceWith,
    RepeatWith,
    Lowercase,
    Uppercase,
    /// A path's components, its `Iter` and its `Ancestors`, each a record of its namespace.
    PathComponents,
    PathIter,
    PathAncestors,
    /// A closure that holds values a clone copies.
    Remade,
    /// What holds nothing a clone copies.
    Shared,
}

impl CloneFunction {
    pub const fn namespace(self) -> RuntimeValue {
        match self {
            Self::HashSetDifference | Self::HashSetUnion | Self::HashSetSymmetricDifference => {
                RuntimeValue::HashSet
            }
            Self::BTreeSetDifference
            | Self::BTreeSetIntersection
            | Self::BTreeSetUnion
            | Self::BTreeSetSymmetricDifference => RuntimeValue::BTreeSet,
            Self::TextEscape
            | Self::EncodeUtf16
            | Self::StrPieces
            | Self::StrMatchIndices
            | Self::StrMatchIndicesWide
            | Self::CrossedMatchIndices
            | Self::PlacedPieces
            | Self::PlacedIndices
            | Self::PlacedIndicesWide
            | Self::CrossedPlacedIndices => RuntimeValue::Str,
            Self::SlicePieces | Self::ChunkBy | Self::EscapeAscii | Self::Utf8Chunks => {
                RuntimeValue::Vec
            }
            Self::CStrBytes => RuntimeValue::CStr,
            Self::DecodeUtf16 => RuntimeValue::Char,
            Self::Lowercase => RuntimeValue::ToLowercase,
            Self::PathComponents => RuntimeValue::PathComponents,
            Self::PathIter => RuntimeValue::PathIter,
            Self::PathAncestors => RuntimeValue::PathAncestors,
            Self::Uppercase => RuntimeValue::ToUppercase,
            Self::Remade | Self::Shared => RuntimeValue::Closure,
            Self::Array
            | Self::VecArray
            | Self::RustArray
            | Self::OptionArray
            | Self::VecDequeArray
            | Self::Uncounted
            | Self::Text
            | Self::CrossedText
            | Self::CrossedEnumerate
            | Self::Record
            | Self::Map
            | Self::Filter
            | Self::FilterMap
            | Self::Enumerate
            | Self::Zip
            | Self::Chain
            | Self::Take
            | Self::Skip
            | Self::TakeWhile
            | Self::SkipWhile
            | Self::MapWhile
            | Self::StepBy
            | Self::Rev
            | Self::FlatMap
            | Self::Flatten
            | Self::Scan
            | Self::Inspect
            | Self::Fuse
            | Self::Cycle
            | Self::Peekable
            | Self::Successors
            | Self::FromFn
            | Self::OnceWith
            | Self::RepeatWith
            | Self::Repeat
            | Self::RepeatN
            | Self::Copied => RuntimeValue::Iter,
        }
    }

    /// Whether the record is made by calling the function; a case mapping's is the value.
    pub const fn is_made(self) -> bool {
        !matches!(
            self,
            Self::Lowercase
                | Self::Uppercase
                | Self::PathComponents
                | Self::PathIter
                | Self::PathAncestors
        )
    }

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Array => "cloneArray",
            Self::VecArray => "cloneVecArray",
            Self::RustArray => "cloneRustArray",
            Self::OptionArray => "cloneOptionArray",
            Self::VecDequeArray => "cloneVecDequeArray",
            Self::Uncounted => "cloneUncounted",
            Self::Text => "cloneText",
            Self::StrPieces => "cloneStrPieces",
            Self::StrMatchIndices => "cloneStrMatchIndices",
            Self::StrMatchIndicesWide => "cloneStrMatchIndicesWide",
            Self::CrossedMatchIndices => "cloneCrossedMatchIndices",
            Self::PlacedPieces => "clonePlacedPieces",
            Self::PlacedIndices => "clonePlacedIndices",
            Self::PlacedIndicesWide => "clonePlacedIndicesWide",
            Self::CrossedPlacedIndices => "cloneCrossedPlacedIndices",
            Self::CrossedText => "cloneCrossedText",
            Self::CrossedEnumerate => "cloneCrossedEnumerate",
            Self::Record => "cloneRecord",
            Self::Map => "cloneMap",
            Self::Filter => "cloneFilter",
            Self::FilterMap => "cloneFilterMap",
            Self::Enumerate => "cloneEnumerate",
            Self::Zip => "cloneZip",
            Self::Chain => "cloneChain",
            Self::Take => "cloneTake",
            Self::Skip => "cloneSkip",
            Self::TakeWhile => "cloneTakeWhile",
            Self::SkipWhile => "cloneSkipWhile",
            Self::MapWhile => "cloneMapWhile",
            Self::StepBy => "cloneStepBy",
            Self::Rev => "cloneRev",
            Self::FlatMap => "cloneFlatMap",
            Self::Flatten => "cloneFlatten",
            Self::Scan => "cloneScan",
            Self::Inspect => "cloneInspect",
            Self::Fuse => "cloneFuse",
            Self::Cycle => "cloneCycle",
            Self::Peekable => "clonePeekable",
            Self::Successors => "cloneSuccessors",
            Self::FromFn => "cloneFromFn",
            Self::Repeat => "cloneRepeat",
            Self::RepeatN => "cloneRepeatN",
            Self::Copied => "cloneCopied",
            Self::HashSetDifference | Self::BTreeSetDifference => "cloneDifference",
            Self::HashSetUnion | Self::BTreeSetUnion => "cloneUnion",
            Self::HashSetSymmetricDifference | Self::BTreeSetSymmetricDifference => {
                "cloneSymmetricDifference"
            }
            Self::BTreeSetIntersection => "cloneIntersection",
            Self::TextEscape => "cloneTextEscape",
            Self::EncodeUtf16 => "cloneEncodeUtf16",
            Self::DecodeUtf16 => "cloneDecodeUtf16",
            Self::EscapeAscii => "cloneEscapeAscii",
            Self::Utf8Chunks => "cloneUtf8Chunks",
            Self::CStrBytes => "cloneBytes",
            Self::SlicePieces => "cloneSlicePieces",
            Self::ChunkBy => "cloneChunkBy",
            Self::OnceWith => "cloneOnceWith",
            Self::RepeatWith => "cloneRepeatWith",
            Self::Lowercase
            | Self::Uppercase
            | Self::PathComponents
            | Self::PathIter
            | Self::PathAncestors => "Clone",
            Self::Remade => "cloneRemade",
            Self::Shared => "cloneShared",
        }
    }
}
