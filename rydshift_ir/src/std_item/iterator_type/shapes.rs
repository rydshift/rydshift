//! What each standard iterator names of its type arguments, holds of them and clones.

use super::{ClonePart, NamedTypes, StdIterator};

impl StdIterator {
    /// The types a back end is given beside the item to name the iterator, after the item:
    /// what the iterator it adapts gives, what its closure gives, and what a scan keeps.
    pub fn named_types(self) -> NamedTypes {
        match self {
            Self::CStrBytes => NamedTypes::Stepped,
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
            | Self::AsciiEscapeDefault
            | Self::CharEscapeUnicode
            | Self::StrEscapeDefault
            | Self::StrEscapeUnicode
            | Self::DecodeUtf16
            | Self::EscapeAscii
            | Self::Utf8Chunks
            | Self::ChunkBy
            | Self::ChunkByMut
            | Self::Extracting(_)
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
            | Self::ReadDir
            | Self::CommandArgs
            | Self::CommandEnvs => NamedTypes::Item,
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
            | Self::Extracting(_)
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
            | Self::AsciiEscapeDefault
            | Self::CharEscapeUnicode
            | Self::StrEscapeDefault
            | Self::StrEscapeUnicode
            | Self::EscapeAscii
            | Self::Utf8Chunks
            | Self::CStrBytes
            | Self::PathComponents
            | Self::PathIter
            | Self::PathAncestors
            | Self::Args
            | Self::ArgsOs
            | Self::Vars
            | Self::VarsOs
            | Self::SplitPaths
            | Self::ReadDir
            | Self::CommandArgs
            | Self::CommandEnvs => 0,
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
            | Self::AsciiEscapeDefault
            | Self::CharEscapeUnicode
            | Self::StrEscapeDefault
            | Self::StrEscapeUnicode
            | Self::EscapeAscii
            | Self::Utf8Chunks
            | Self::CStrBytes
            | Self::ChunkByMut
            | Self::Extracting(_)
            | Self::PathComponents
            | Self::PathIter
            | Self::PathAncestors
            | Self::Args
            | Self::ArgsOs
            | Self::Vars
            | Self::VarsOs
            | Self::SplitPaths
            | Self::ReadDir
            | Self::CommandArgs
            | Self::CommandEnvs => &[],
        }
    }
}
