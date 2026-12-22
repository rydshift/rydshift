//! Which record a standard iterator's type is written by, and which of its proof's nested proofs
//! the records it is made of are.

use rydshift_ir::std_item::StdType;
use rydshift_ir::std_item::iterator_type::{Drainer, Extractor, Lender, Owner, StdIterator};
use rydshift_ir::types::{IntType, Type};

use super::record::IterDebugRecord;

/// Which of a proof's nested proofs a record is made of.
#[derive(Clone, Copy)]
pub(super) enum Parts {
    /// Those at these positions.
    At(&'static [usize]),
    /// Each of `Debug`, in order: the impl bounds traits of other kinds among them.
    Debugs,
}

/// The record of a standard iterator of type `ty` and which of its proof's nested proofs the
/// records it is made of are; `None` for a type that is no such iterator.
pub(super) fn record_of(ty: &Type) -> Option<(IterDebugRecord, Parts)> {
    const NONE: Parts = Parts::At(&[]);
    const FIRST: Parts = Parts::At(&[0]);
    Some(match ty {
        Type::Std(StdType::SliceIter, _) => (IterDebugRecord::SliceIter, FIRST),
        Type::Std(StdType::SliceIterMut, _) => (IterDebugRecord::SliceIterMut, FIRST),
        Type::Std(StdType::OptionIter, _) => (IterDebugRecord::OptionIter, FIRST),
        Type::Std(StdType::Bytes, _) => (IterDebugRecord::Bytes, NONE),
        Type::Std(StdType::Chars, _) => (IterDebugRecord::Chars, NONE),
        Type::Std(StdType::CharIndices, _) => (IterDebugRecord::CharIndices, NONE),
        // The iterator it holds, then what it took a peek at.
        Type::Std(StdType::Peekable, _) => (IterDebugRecord::Peekable, Parts::At(&[0, 2])),
        // The elements of the slice each windows.
        Type::Std(StdType::Chunks | StdType::Windows, _) => (IterDebugRecord::SliceWindows, FIRST),
        // A search of text writes its searcher's state, by the runtime's class it is.
        Type::Std(StdType::StrSplit | StdType::SplitWhitespace | StdType::Lines, _) => {
            (IterDebugRecord::StrPieces, NONE)
        }
        // A map's pairs, by the keys' and the values' records; its keys or its values.
        Type::Std(StdType::HashMapIter | StdType::HashMapIntoIter | StdType::BTreeMapRange, _) => {
            (IterDebugRecord::Entries, Parts::At(&[0, 1]))
        }
        Type::Std(StdType::MapKeys | StdType::MapValues, _) => (IterDebugRecord::Listed, FIRST),
        Type::Std(StdType::MapIntoKeys | StdType::MapIntoValues, _) => {
            (IterDebugRecord::HalfListed, FIRST)
        }
        Type::Std(StdType::Iterated(kind), arguments) => match kind {
            StdIterator::Owning(Owner::Vec) => (IterDebugRecord::VecIntoIter, FIRST),
            StdIterator::Owning(Owner::Array) => (IterDebugRecord::ArrayIntoIter, FIRST),
            StdIterator::Owning(Owner::Option) => (IterDebugRecord::OptionIntoIter, FIRST),
            StdIterator::Once => (IterDebugRecord::Once, FIRST),
            StdIterator::Empty => (IterDebugRecord::Empty, NONE),
            StdIterator::Map => (IterDebugRecord::Map, FIRST),
            StdIterator::Filter => (IterDebugRecord::Filter, FIRST),
            StdIterator::FilterMap => (IterDebugRecord::FilterMap, FIRST),
            StdIterator::Rev => (IterDebugRecord::Rev, FIRST),
            StdIterator::Inspect => (IterDebugRecord::Inspect, FIRST),
            StdIterator::Copied => (IterDebugRecord::Copied, FIRST),
            StdIterator::Cloned => (IterDebugRecord::Cloned, FIRST),
            StdIterator::Enumerate => (IterDebugRecord::Enumerate, FIRST),
            StdIterator::Take => (IterDebugRecord::Take, FIRST),
            StdIterator::Skip => (IterDebugRecord::Skip, FIRST),
            StdIterator::TakeWhile => (IterDebugRecord::TakeWhile, FIRST),
            StdIterator::SkipWhile => (IterDebugRecord::SkipWhile, FIRST),
            StdIterator::StepBy => (IterDebugRecord::StepBy, FIRST),
            StdIterator::Fuse => (IterDebugRecord::Fuse, FIRST),
            StdIterator::Repeat => (IterDebugRecord::Repeat, FIRST),
            StdIterator::RepeatN => (IterDebugRecord::RepeatN, FIRST),
            StdIterator::Chain => (IterDebugRecord::Chain, Parts::At(&[0, 1])),
            StdIterator::Zip => (IterDebugRecord::Zip, Parts::At(&[0, 1])),
            StdIterator::Owning(Owner::Result) => (IterDebugRecord::ResultIntoIter, FIRST),
            // A deque's iterator writes what each of its two slices' iterators has left; a heap's
            // its elements in the heap's order, as a slice's and a vector's write theirs.
            StdIterator::Borrowing(Lender::VecDeque) => (IterDebugRecord::DequeIter, FIRST),
            // A list's iterators write what they have left as a list, and the borrowing ones how
            // much.
            StdIterator::Borrowing(Lender::LinkedList) | StdIterator::Owning(Owner::LinkedList) => {
                (IterDebugRecord::ListIter, FIRST)
            }
            StdIterator::Borrowing(Lender::LinkedListMut) => (IterDebugRecord::ListIterMut, FIRST),
            StdIterator::Owning(Owner::VecDeque | Owner::BinaryHeap) => {
                (IterDebugRecord::VecIntoIter, FIRST)
            }
            StdIterator::Borrowing(Lender::BinaryHeap) => (IterDebugRecord::SliceIter, FIRST),
            // What lends mutably writes what each place it lends holds.
            StdIterator::Borrowing(Lender::VecDequeMut) => (IterDebugRecord::DequeIterMut, FIRST),
            StdIterator::Borrowing(Lender::OptionMut) => (IterDebugRecord::OptionIterMut, FIRST),
            StdIterator::Borrowing(Lender::ResultMut) => (IterDebugRecord::ResultIterMut, FIRST),
            StdIterator::Borrowing(Lender::MapMut | Lender::BTreeMapRangeMut) => {
                (IterDebugRecord::EntriesMut, Parts::At(&[0, 1]))
            }
            StdIterator::Borrowing(Lender::MapValuesMut) => (IterDebugRecord::ListedMut, FIRST),
            StdIterator::Owning(Owner::BTreeSet) => (IterDebugRecord::SetIntoIter, FIRST),
            StdIterator::Owning(Owner::HashSet) => (IterDebugRecord::Listed, FIRST),
            StdIterator::Draining(Drainer::Vec) => (IterDebugRecord::VecDrain, FIRST),
            StdIterator::Draining(Drainer::BinaryHeap) => (IterDebugRecord::HeapDrain, FIRST),
            // A string's drain writes the text it has left, a deque's the counts it keeps.
            StdIterator::Draining(Drainer::String) => (IterDebugRecord::StringDrain, NONE),
            StdIterator::Draining(Drainer::VecDeque) => (IterDebugRecord::DequeDrain, NONE),
            StdIterator::Borrowing(Lender::Result) => (IterDebugRecord::ResultIter, FIRST),
            StdIterator::Borrowing(Lender::HashSet) => (IterDebugRecord::Listed, FIRST),
            // A B-tree set's iterator writes itself as a slice's does.
            StdIterator::Borrowing(Lender::BTreeSet) => (IterDebugRecord::SliceIter, FIRST),
            StdIterator::BTreeSetRange => (IterDebugRecord::SetRange, FIRST),
            // A hash table's drain of pairs is handed the keys' and the values' records.
            StdIterator::HashDrain => (IterDebugRecord::HashDrainListed, Parts::Debugs),
            StdIterator::HashSetDifference
            | StdIterator::HashSetIntersection
            | StdIterator::HashSetUnion
            | StdIterator::HashSetSymmetricDifference => {
                (IterDebugRecord::HashSetOperation, Parts::Debugs)
            }
            StdIterator::BTreeSetDifference => (IterDebugRecord::BTreeSetDifference, Parts::Debugs),
            StdIterator::BTreeSetIntersection => {
                (IterDebugRecord::BTreeSetIntersection, Parts::Debugs)
            }
            StdIterator::BTreeSetUnion => (IterDebugRecord::BTreeSetUnion, Parts::Debugs),
            StdIterator::BTreeSetSymmetricDifference => {
                (IterDebugRecord::BTreeSetSymmetricDifference, Parts::Debugs)
            }
            StdIterator::Cycle => (IterDebugRecord::Cycle, FIRST),
            StdIterator::MapWhile => (IterDebugRecord::MapWhile, FIRST),
            // The iterator it adapts, then its state.
            StdIterator::Scan => (IterDebugRecord::Scan, Parts::At(&[0, 1])),
            StdIterator::FromFn => (IterDebugRecord::FromFn, NONE),
            StdIterator::Successors => (IterDebugRecord::Successors, FIRST),
            // The iterator it adapts, then the inner iterator it holds.
            StdIterator::FlatMap => (IterDebugRecord::FlatMap, Parts::Debugs),
            StdIterator::Flatten => (IterDebugRecord::Flatten, Parts::Debugs),
            // The reader each holds.
            StdIterator::IoBytes => (IterDebugRecord::IoBytes, FIRST),
            StdIterator::IoLines => (IterDebugRecord::IoLines, FIRST),
            StdIterator::IoSplit => (IterDebugRecord::IoSplit, FIRST),
            // The elements of the slice each cuts.
            StdIterator::SlicePieces | StdIterator::SlicePiecesMut => {
                (IterDebugRecord::SlicePieces, FIRST)
            }
            StdIterator::Borrowing(
                Lender::ChunksExact | Lender::RChunks | Lender::RChunksExact,
            ) => (IterDebugRecord::SliceWindows, FIRST),
            StdIterator::StrPieces => (IterDebugRecord::StrPieces, NONE),
            // The characters it has left and the escape part way through.
            StdIterator::StrEscapeDebug => (IterDebugRecord::StrEscapeDebug, NONE),
            // What its `Display` writes, quoted.
            StdIterator::Borrowing(Lender::CharEscapeDebug) => {
                (IterDebugRecord::CharEscapeDebug, NONE)
            }
            StdIterator::CharEscapeDefault => (IterDebugRecord::CharEscapeDefault, NONE),
            StdIterator::AsciiEscapeDefault => (IterDebugRecord::AsciiEscapeDefault, NONE),
            StdIterator::CharEscapeUnicode => (IterDebugRecord::CharEscapeUnicode, NONE),
            StdIterator::StrEscapeDefault => (IterDebugRecord::StrEscapeDefault, NONE),
            StdIterator::StrEscapeUnicode => (IterDebugRecord::StrEscapeUnicode, NONE),
            StdIterator::EncodeUtf16 => (IterDebugRecord::EncodeUtf16, NONE),
            // The units' iterator it decodes.
            StdIterator::DecodeUtf16 => (IterDebugRecord::DecodeUtf16, FIRST),
            StdIterator::Utf8Chunks => (IterDebugRecord::Utf8Chunks, NONE),
            // Its pointer, and the slice of the target's `c_char` its marker names.
            StdIterator::CStrBytes if arguments.get(1) == Some(&Type::Int(IntType::U8)) => {
                (IterDebugRecord::CStrBytesUnsigned, NONE)
            }
            StdIterator::CStrBytes => (IterDebugRecord::CStrBytes, NONE),
            StdIterator::EscapeAscii => (IterDebugRecord::EscapeAscii, NONE),
            // The elements of the slice it has left.
            StdIterator::ChunkBy | StdIterator::ChunkByMut => (IterDebugRecord::ChunkBy, FIRST),
            StdIterator::Extracting(Extractor::Vec) => (IterDebugRecord::ExtractIf, FIRST),
            StdIterator::Extracting(Extractor::LinkedList) => {
                (IterDebugRecord::ListExtractIf, FIRST)
            }
            StdIterator::Extracting(Extractor::HashMap | Extractor::HashSet) => {
                (IterDebugRecord::HashExtractIf, NONE)
            }
            // The pair or the key it peeks at.
            StdIterator::Extracting(Extractor::BTreeMap) => {
                (IterDebugRecord::BTreeMapExtractIf, Parts::At(&[0, 1]))
            }
            StdIterator::Extracting(Extractor::BTreeSet) => {
                (IterDebugRecord::BTreeSetExtractIf, FIRST)
            }
            StdIterator::OnceWith => (IterDebugRecord::OnceWith, NONE),
            StdIterator::RepeatWith => (IterDebugRecord::RepeatWith, NONE),
            // The elements of what is left over, beside the layout the slice's address needs.
            StdIterator::Borrowing(Lender::ChunksMut) => (IterDebugRecord::MutWindows, FIRST),
            // A path's iterators write what is left of the path: their namespace's own records.
            StdIterator::PathComponents | StdIterator::PathIter | StdIterator::PathAncestors => {
                return None;
            }
            // The environment's write what they have left: their namespace's own records.
            StdIterator::Args
            | StdIterator::ArgsOs
            | StdIterator::Vars
            | StdIterator::VarsOs
            | StdIterator::SplitPaths
            | StdIterator::ReadDir
            | StdIterator::CommandArgs
            | StdIterator::CommandEnvs => return None,
        },
        Type::Unit
        | Type::Never
        | Type::Bool
        | Type::Char
        | Type::Str
        | Type::Int(_)
        | Type::Float(_)
        | Type::Reference { .. }
        | Type::RawPointer { .. }
        | Type::Tuple(_)
        | Type::Array { .. }
        | Type::Slice(_)
        | Type::Function { .. }
        | Type::TraitObject(_)
        | Type::Host(_)
        | Type::Adt(..)
        | Type::Std(_, _)
        | Type::Parameter(_)
        | Type::Projection { .. } => return None,
    })
}
