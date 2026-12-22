//! How the runtime clones each standard iterator: its function, and the type arguments it is
//! handed.

use rydshift_ir::std_item::iterator_type::{Owner, StdIterator};
use rydshift_ir::types::Type;

use super::super::super::super::TsCodegen;
use super::super::super::super::runtime::clones::CloneFunction;
use super::RuntimeClone;
use crate::decisions::IntegerHolding;

impl<'a> TsCodegen<'_, 'a> {
    /// How the runtime clones the standard iterator `kind`, from its type's `arguments`.
    pub(super) fn iterated_clone(&self, kind: StdIterator, arguments: &[Type]) -> RuntimeClone<'a> {
        let (_, class_arguments) = self.iterated_class(kind, arguments);
        let item = || {
            arguments
                .first()
                .map_or_else(|| self.js.ty_never(), |item| self.compile_type(item))
        };
        let (function, type_arguments) = match kind {
            StdIterator::Map => (CloneFunction::Map, class_arguments),
            StdIterator::Filter => (CloneFunction::Filter, class_arguments),
            StdIterator::FilterMap => (CloneFunction::FilterMap, class_arguments),
            StdIterator::Enumerate if self.program.integers == IntegerHolding::Exact => {
                let source = match arguments.first() {
                    Some(Type::Tuple(parts)) => parts
                        .get(1)
                        .map_or_else(|| self.js.ty_never(), |part| self.compile_type(part)),
                    Some(_) | None => self.js.ty_never(),
                };
                (CloneFunction::CrossedEnumerate, vec![source, item()])
            }
            StdIterator::Enumerate => (CloneFunction::Enumerate, class_arguments),
            StdIterator::Zip => (CloneFunction::Zip, class_arguments),
            StdIterator::Chain => (CloneFunction::Chain, class_arguments),
            StdIterator::Take => (CloneFunction::Take, class_arguments),
            StdIterator::Skip => (CloneFunction::Skip, class_arguments),
            StdIterator::TakeWhile => (CloneFunction::TakeWhile, class_arguments),
            StdIterator::SkipWhile => (CloneFunction::SkipWhile, class_arguments),
            StdIterator::MapWhile => (CloneFunction::MapWhile, class_arguments),
            StdIterator::StepBy => (CloneFunction::StepBy, class_arguments),
            StdIterator::Rev => (CloneFunction::Rev, class_arguments),
            StdIterator::FlatMap => (CloneFunction::FlatMap, class_arguments),
            StdIterator::Flatten => (CloneFunction::Flatten, class_arguments),
            StdIterator::Scan => (CloneFunction::Scan, class_arguments),
            StdIterator::Inspect => (CloneFunction::Inspect, class_arguments),
            StdIterator::Fuse => (CloneFunction::Fuse, class_arguments),
            StdIterator::Cycle => (CloneFunction::Cycle, class_arguments),
            StdIterator::Successors => (CloneFunction::Successors, class_arguments),
            StdIterator::FromFn => (CloneFunction::FromFn, class_arguments),
            StdIterator::Repeat => (CloneFunction::Repeat, class_arguments),
            StdIterator::RepeatN => (CloneFunction::RepeatN, class_arguments),
            StdIterator::Cloned | StdIterator::Copied => (CloneFunction::Copied, vec![item()]),
            StdIterator::Once | StdIterator::Owning(Owner::Option | Owner::Result) => {
                (CloneFunction::OptionArray, vec![item()])
            }
            StdIterator::Owning(Owner::Vec | Owner::BinaryHeap) => {
                (CloneFunction::VecArray, vec![item()])
            }
            StdIterator::Owning(Owner::Array) => (CloneFunction::RustArray, vec![item()]),
            StdIterator::Owning(Owner::VecDeque) => (CloneFunction::VecDequeArray, vec![item()]),
            // A list's `IntoIter` is an array iterator of what it has left.
            StdIterator::Owning(Owner::LinkedList) => (CloneFunction::Array, vec![item()]),
            StdIterator::Empty | StdIterator::Borrowing(_) | StdIterator::HashDrain => {
                (CloneFunction::Array, vec![item()])
            }
            // A search of text clones its searcher, by the runtime's class it is; match indices
            // whose offsets cross out of the runtime are a mapping of its own.
            StdIterator::StrPieces
                if arguments
                    .first()
                    .and_then(|item| self.crossed_item_types(item))
                    .is_some() =>
            {
                if self.places_pieces() {
                    (CloneFunction::CrossedPlacedIndices, vec![item()])
                } else {
                    (CloneFunction::CrossedMatchIndices, vec![item()])
                }
            }
            StdIterator::StrPieces if matches!(arguments.first(), Some(Type::Tuple(_))) => {
                match (self.program.integers, self.places_pieces()) {
                    (IntegerHolding::Bigint, false) => {
                        (CloneFunction::StrMatchIndicesWide, Vec::new())
                    }
                    (IntegerHolding::Bigint, true) => {
                        (CloneFunction::PlacedIndicesWide, Vec::new())
                    }
                    (IntegerHolding::Exact | IntegerHolding::Number, false) => {
                        (CloneFunction::StrMatchIndices, Vec::new())
                    }
                    (IntegerHolding::Exact | IntegerHolding::Number, true) => {
                        (CloneFunction::PlacedIndices, Vec::new())
                    }
                }
            }
            StdIterator::StrPieces if self.places_pieces() => {
                (CloneFunction::PlacedPieces, Vec::new())
            }
            StdIterator::StrPieces => (CloneFunction::StrPieces, Vec::new()),
            StdIterator::BTreeSetRange => (CloneFunction::Uncounted, vec![item()]),
            StdIterator::HashSetDifference | StdIterator::HashSetIntersection => {
                (CloneFunction::HashSetDifference, vec![item()])
            }
            StdIterator::HashSetUnion => (CloneFunction::HashSetUnion, vec![item()]),
            StdIterator::HashSetSymmetricDifference => {
                (CloneFunction::HashSetSymmetricDifference, vec![item()])
            }
            StdIterator::BTreeSetDifference => (CloneFunction::BTreeSetDifference, vec![item()]),
            StdIterator::BTreeSetIntersection => {
                (CloneFunction::BTreeSetIntersection, vec![item()])
            }
            StdIterator::BTreeSetUnion => (CloneFunction::BTreeSetUnion, vec![item()]),
            StdIterator::BTreeSetSymmetricDifference => {
                (CloneFunction::BTreeSetSymmetricDifference, vec![item()])
            }
            StdIterator::StrEscapeDebug
            | StdIterator::StrEscapeDefault
            | StdIterator::StrEscapeUnicode => (CloneFunction::TextEscape, Vec::new()),
            // A `char`'s escape is the array of what it writes.
            StdIterator::CharEscapeDefault
            | StdIterator::CharEscapeUnicode
            | StdIterator::AsciiEscapeDefault => (CloneFunction::Array, vec![item()]),
            StdIterator::EncodeUtf16 => (CloneFunction::EncodeUtf16, Vec::new()),
            StdIterator::DecodeUtf16 => (CloneFunction::DecodeUtf16, Vec::new()),
            StdIterator::EscapeAscii => (CloneFunction::EscapeAscii, Vec::new()),
            StdIterator::Utf8Chunks => (CloneFunction::Utf8Chunks, Vec::new()),
            StdIterator::CStrBytes => (CloneFunction::CStrBytes, Vec::new()),
            StdIterator::OnceWith => (CloneFunction::OnceWith, vec![item()]),
            StdIterator::RepeatWith => (CloneFunction::RepeatWith, vec![item()]),
            StdIterator::SlicePieces => (CloneFunction::SlicePieces, Vec::new()),
            StdIterator::ChunkBy => (CloneFunction::ChunkBy, Vec::new()),
            StdIterator::PathComponents => (CloneFunction::PathComponents, Vec::new()),
            StdIterator::PathIter => (CloneFunction::PathIter, Vec::new()),
            StdIterator::PathAncestors => (CloneFunction::PathAncestors, Vec::new()),
            // Rust gives the mutable pieces and runs, the environment's and a reader's iterators,
            // the drains and what a set gives up by value no `Clone`, so rustc never asks for theirs.
            StdIterator::SlicePiecesMut
            | StdIterator::ChunkByMut
            | StdIterator::Extracting(_)
            | StdIterator::Args
            | StdIterator::ArgsOs
            | StdIterator::Vars
            | StdIterator::VarsOs
            | StdIterator::SplitPaths
            | StdIterator::ReadDir
            | StdIterator::CommandArgs
            | StdIterator::CommandEnvs
            | StdIterator::IoBytes
            | StdIterator::IoLines
            | StdIterator::IoSplit
            | StdIterator::Owning(Owner::BTreeSet | Owner::HashSet)
            | StdIterator::Draining(_) => (CloneFunction::SlicePieces, Vec::new()),
        };
        RuntimeClone {
            function,
            type_arguments,
            parts: kind.clone_parts(),
        }
    }
}
