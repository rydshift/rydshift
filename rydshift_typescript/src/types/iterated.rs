//! The runtime's class of each standard iterator the IR names by its kind.

use oxc_ast::ast::TSType;
use rydshift_ir::std_item::iterator_type::{Owner, StdIterator};
use rydshift_ir::types::Type;

use super::super::TsCodegen;
use super::super::runtime::types::RuntimeType;
use crate::decisions::IntegerHolding;

impl<'a> TsCodegen<'_, 'a> {
    /// The runtime's class a standard iterator `kind` is, from its type's `arguments`: its
    /// item, then the types `StdIterator::named_types` names.
    pub(super) fn iterated_type(&self, kind: StdIterator, arguments: &[Type]) -> TSType<'a> {
        let (class, parts) = self.iterated_class(kind, arguments);
        self.runtime_type_with_arguments(class, parts)
    }

    /// The runtime's class a standard iterator `kind` is, and its type arguments.
    pub(crate) fn iterated_class(
        &self,
        kind: StdIterator,
        arguments: &[Type],
    ) -> (RuntimeType, Vec<TSType<'a>>) {
        let js = &self.js;
        let part = |index: usize| {
            arguments
                .get(index)
                .map_or_else(|| js.ty_never(), |part| self.compile_type(part))
        };
        let item = part(0);
        // An item that is a pair, of `zip` and `enumerate`: its parts.
        let pair = |index: usize| match arguments.first() {
            Some(Type::Tuple(parts)) => parts
                .get(index)
                .map_or_else(|| js.ty_never(), |part| self.compile_type(part)),
            _ => js.ty_never(),
        };
        match kind {
            StdIterator::Map => (RuntimeType::MapIter, vec![part(1), item]),
            StdIterator::Cloned | StdIterator::Copied => {
                (RuntimeType::MapIter, vec![part(0), item])
            }
            StdIterator::FilterMap => (RuntimeType::FilterMapIter, vec![part(1), item]),
            StdIterator::MapWhile => (RuntimeType::MapWhileIter, vec![part(1), item]),
            StdIterator::Flatten => (RuntimeType::FlattenIter, vec![part(1), item]),
            StdIterator::FlatMap => (RuntimeType::FlatMapIter, vec![part(1), part(2), item]),
            StdIterator::Scan => {
                let borrow = arguments
                    .get(2)
                    .map_or_else(|| js.ty_never(), |state| self.mutable_target(state));
                (RuntimeType::ScanIter, vec![part(1), part(2), item, borrow])
            }
            StdIterator::Zip => (RuntimeType::ZipIter, vec![pair(0), pair(1)]),
            StdIterator::Enumerate => match self.program.integers {
                IntegerHolding::Number => (RuntimeType::EnumerateIter, vec![pair(1)]),
                // What the runtime still holds is its own enumerator, whose index alone it counts:
                // the items are what the iterator it enumerates yields, as the program holds them.
                IntegerHolding::Exact if self.runtime_held.get() => (
                    RuntimeType::EnumerateIter,
                    vec![self.as_program(|| pair(1))],
                ),
                // Crossing its yielded `usize` out of the number-held runtime wraps the
                // concrete enumerator in a mapping adapter.
                IntegerHolding::Exact => (
                    RuntimeType::MapIter,
                    vec![js.ty_tuple(vec![js.ty_number(), pair(1)]), item],
                ),
                IntegerHolding::Bigint => {
                    (RuntimeType::EnumerateIter, vec![pair(1), js.ty_bigint()])
                }
            },
            StdIterator::Chain
            | StdIterator::HashSetUnion
            | StdIterator::HashSetSymmetricDifference => (RuntimeType::ChainIter, vec![item]),
            StdIterator::Filter
            | StdIterator::HashSetDifference
            | StdIterator::HashSetIntersection => (RuntimeType::FilterIter, vec![item]),
            StdIterator::Cycle => (RuntimeType::CycleIter, vec![item]),
            StdIterator::Fuse => (RuntimeType::FuseIter, vec![item]),
            StdIterator::Inspect => (RuntimeType::InspectIter, vec![item]),
            StdIterator::Rev => (RuntimeType::RevIter, vec![item]),
            StdIterator::Skip => (RuntimeType::SkipIter, vec![item]),
            StdIterator::SkipWhile => (RuntimeType::SkipWhileIter, vec![item]),
            StdIterator::StepBy => (RuntimeType::StepByIter, vec![item]),
            StdIterator::Take => (RuntimeType::TakeIter, vec![item]),
            StdIterator::TakeWhile => (RuntimeType::TakeWhileIter, vec![item]),
            StdIterator::FromFn => (RuntimeType::FromFnIter, vec![item]),
            StdIterator::Repeat => (RuntimeType::RepeatIter, vec![item]),
            StdIterator::RepeatN => (RuntimeType::RepeatNIter, vec![item]),
            StdIterator::Successors => (RuntimeType::SuccessorsIter, vec![item]),
            StdIterator::Empty
            | StdIterator::Once
            | StdIterator::Owning(
                Owner::Vec
                | Owner::Array
                | Owner::Option
                | Owner::Result
                | Owner::VecDeque
                | Owner::BinaryHeap
                | Owner::LinkedList,
            )
            | StdIterator::Borrowing(_) => (RuntimeType::ArrayIter, vec![item]),
            StdIterator::HashDrain => (RuntimeType::HashDrain, vec![item]),
            StdIterator::SlicePieces
            | StdIterator::SlicePiecesMut
            | StdIterator::IoBytes
            | StdIterator::IoLines
            | StdIterator::IoSplit
            | StdIterator::Owning(Owner::BTreeSet | Owner::HashSet)
            | StdIterator::Draining(_)
            | StdIterator::ChunkBy
            | StdIterator::ChunkByMut
            | StdIterator::Extracting(_) => (RuntimeType::Iter, vec![item]),
            // A `char`'s escape is the array of what it writes.
            StdIterator::CharEscapeDefault
            | StdIterator::CharEscapeUnicode
            | StdIterator::AsciiEscapeDefault => (RuntimeType::ArrayIter, vec![item]),
            StdIterator::EncodeUtf16 => (RuntimeType::EncodeUtf16, Vec::new()),
            StdIterator::DecodeUtf16 => (RuntimeType::DecodeUtf16, Vec::new()),
            StdIterator::Utf8Chunks => (RuntimeType::Utf8Chunks, Vec::new()),
            StdIterator::CStrBytes => (RuntimeType::CStrBytes, Vec::new()),
            StdIterator::PathComponents => (RuntimeType::PathComponents, Vec::new()),
            StdIterator::PathIter => (RuntimeType::PathIter, Vec::new()),
            StdIterator::PathAncestors => (RuntimeType::PathAncestors, Vec::new()),
            // The environment's are of the program's strings, or of operating-system text.
            StdIterator::Args => (RuntimeType::EnvArgs, vec![item]),
            StdIterator::ArgsOs => (RuntimeType::EnvArgsOs, Vec::new()),
            StdIterator::Vars => (RuntimeType::EnvVars, vec![pair(0)]),
            StdIterator::CommandArgs => (RuntimeType::ProcessCommandArgs, Vec::new()),
            StdIterator::CommandEnvs => (RuntimeType::ProcessCommandEnvs, Vec::new()),
            StdIterator::VarsOs => (RuntimeType::EnvVarsOs, Vec::new()),
            StdIterator::SplitPaths => (RuntimeType::SplitPaths, Vec::new()),
            StdIterator::ReadDir => (RuntimeType::FsReadDir, Vec::new()),
            StdIterator::OnceWith => (RuntimeType::OnceWith, vec![item]),
            StdIterator::RepeatWith => (RuntimeType::RepeatWith, vec![item]),
            StdIterator::StrPieces
                if arguments
                    .first()
                    .and_then(|item| self.crossed_item_types(item))
                    .is_some() =>
            {
                let (source, output) = arguments
                    .first()
                    .and_then(|item| self.crossed_item_types(item))
                    .unwrap_or_else(|| (js.ty_never(), js.ty_never()));
                (RuntimeType::MapIter, vec![source, output])
            }
            StdIterator::BTreeSetRange => (RuntimeType::UncountedIter, vec![item]),
            // Placed text is searched by the runtime's class that places each piece it finds,
            // whose match offsets are numbers unless every integer is a bigint.
            StdIterator::StrPieces if self.places_pieces() => {
                if matches!(arguments.first(), Some(Type::Tuple(_))) {
                    let index = if self.program.integers == IntegerHolding::Bigint {
                        js.ty_bigint()
                    } else {
                        js.ty_number()
                    };
                    (RuntimeType::PlacedIndices, vec![index])
                } else {
                    (RuntimeType::PlacedPieces, Vec::new())
                }
            }
            // The pieces of a search of text are each the runtime's class of its own.
            StdIterator::StrPieces => (RuntimeType::Iter, vec![item]),
            StdIterator::BTreeSetDifference => (RuntimeType::BTreeSetDifference, vec![item]),
            StdIterator::BTreeSetIntersection => (RuntimeType::BTreeSetIntersection, vec![item]),
            StdIterator::BTreeSetUnion => (RuntimeType::BTreeSetUnion, vec![item]),
            StdIterator::BTreeSetSymmetricDifference => {
                (RuntimeType::BTreeSetSymmetricDifference, vec![item])
            }
            // Each character or byte escaped by a function of the runtime's, which gives an
            // iterable.
            StdIterator::StrEscapeDebug
            | StdIterator::StrEscapeDefault
            | StdIterator::StrEscapeUnicode
            | StdIterator::EscapeAscii => (
                RuntimeType::FlatMapIter,
                vec![part(0), js.ty_ref("Iterable", vec![part(0)]), part(0)],
            ),
        }
    }
}
