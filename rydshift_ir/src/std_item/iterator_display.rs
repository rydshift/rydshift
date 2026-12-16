//! What the standard iterators that Rust gives a `Display` write.

use super::iterator_type::{Lender, StdIterator};

impl StdIterator {
    /// What its `Display` writes, where Rust gives it one: what it has left to give.
    pub const fn display(self) -> Option<IteratorDisplay> {
        match self {
            Self::Borrowing(Lender::CharEscapeDebug) => Some(IteratorDisplay::CharEscapeDebug),
            Self::CharEscapeDefault | Self::CharEscapeUnicode => Some(IteratorDisplay::CharEscape),
            Self::StrEscapeDebug | Self::StrEscapeDefault | Self::StrEscapeUnicode => {
                Some(IteratorDisplay::TextEscape)
            }
            Self::EscapeAscii => Some(IteratorDisplay::EscapeAscii),
            Self::AsciiEscapeDefault => Some(IteratorDisplay::AsciiEscape),
            Self::Borrowing(
                Lender::Result
                | Lender::VecDeque
                | Lender::BinaryHeap
                | Lender::BTreeSet
                | Lender::HashSet
                | Lender::ChunksExact
                | Lender::RChunks
                | Lender::RChunksExact
                | Lender::ChunksMut
                | Lender::OptionMut
                | Lender::ResultMut
                | Lender::VecDequeMut
                | Lender::MapMut
                | Lender::MapValuesMut
                | Lender::BTreeMapRangeMut
                | Lender::LinkedList
                | Lender::LinkedListMut,
            )
            | Self::Chain
            | Self::Cloned
            | Self::Copied
            | Self::Cycle
            | Self::Enumerate
            | Self::Filter
            | Self::FilterMap
            | Self::FlatMap
            | Self::Flatten
            | Self::Fuse
            | Self::Inspect
            | Self::Map
            | Self::MapWhile
            | Self::Rev
            | Self::Scan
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
            | Self::IoBytes
            | Self::IoLines
            | Self::IoSplit
            | Self::Draining(_)
            | Self::EncodeUtf16
            | Self::DecodeUtf16
            | Self::Utf8Chunks
            | Self::CStrBytes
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
            | Self::CommandEnvs => None,
        }
    }
}

/// What a standard iterator's `Display` writes, of those Rust gives one.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[cfg_attr(not(feature = "exhaustive"), non_exhaustive)]
pub enum IteratorDisplay {
    /// A `char`'s `escape_debug`, which writes a `char` it need not escape whole however far it
    /// was stepped.
    CharEscapeDebug,
    /// A `char`'s `escape_default` or `escape_unicode`.
    CharEscape,
    /// Text's escape, each character's in turn.
    TextEscape,
    /// A byte slice's `escape_ascii`.
    EscapeAscii,
    /// A byte's `ascii::escape_default`.
    AsciiEscape,
}
