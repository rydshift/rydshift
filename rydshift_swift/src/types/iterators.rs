//! The Swift type of each standard iterator the runtime holds as a class of its own, and what
//! code may ask of an iterator it makes the runtime's.

use rydshift_ir::std_item::iterator_type::{Owner, StdIterator};
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use crate::SwiftCodegen;
use crate::runtime::{Reading, Runtime};
use crate::swift::Type as SwiftType;

/// What code may ask of an iterator once it is the runtime's.
#[derive(Clone, Copy)]
pub(crate) enum Asked {
    /// Whatever its type's impls give: code still names its type, and a later call may ask it
    /// to step from the back or say its length.
    ByType,
    /// Only what the traits of the trait object it becomes give.
    ByObject,
}

impl SwiftCodegen<'_> {
    /// The runtime class that holds a standard iterator of `kind` whose items and sources are
    /// `arguments`, where its `Debug` or its own methods read it as that class, not an `Iter`.
    pub(super) fn precise_iterator_type(
        &self,
        kind: StdIterator,
        arguments: &[Type],
        span: Option<SpanId>,
    ) -> Option<SwiftType> {
        let item = self.swift_type(arguments.first()?, span)?;
        let source = || self.swift_type(arguments.get(1)?, span);
        let one = |runtime: Runtime| Some(runtime.ty(vec![item.clone()]));
        match kind {
            StdIterator::Owning(Owner::Vec | Owner::Array | Owner::Option | Owner::LinkedList)
            | StdIterator::Once
            | StdIterator::Empty => one(Runtime::Elements),
            StdIterator::Map => Some(Runtime::MapIter.ty(vec![source()?, item])),
            StdIterator::Filter => one(Runtime::FilterIter),
            StdIterator::FilterMap => Some(Runtime::FilterMapIter.ty(vec![source()?, item])),
            StdIterator::Enumerate => match arguments.first()? {
                Type::Tuple(parts) if let [_, source_item] = parts.as_slice() => {
                    Some(Runtime::EnumerateIter.ty(vec![self.swift_type(source_item, span)?]))
                }
                Type::Unit
                | Type::Never
                | Type::Bool
                | Type::Char
                | Type::Str
                | Type::Int(_)
                | Type::Float(_)
                | Type::Reference { .. }
                | Type::Tuple(_)
                | Type::Array { .. }
                | Type::Slice(_)
                | Type::TraitObject(_)
                | Type::Adt(..)
                | Type::Std(..)
                | Type::Parameter(_)
                | Type::Projection { .. }
                | Type::Function { .. }
                | Type::Host(_) => None,
            },
            StdIterator::Take => one(Runtime::TakeIter),
            StdIterator::Skip => one(Runtime::SkipIter),
            StdIterator::TakeWhile => one(Runtime::TakeWhileIter),
            StdIterator::SkipWhile => one(Runtime::SkipWhileIter),
            StdIterator::Rev => one(Runtime::RevIter),
            StdIterator::Fuse => one(Runtime::FuseIter),
            StdIterator::Inspect => one(Runtime::InspectIter),
            StdIterator::StepBy => one(Runtime::StepByIter),
            StdIterator::Repeat => one(Runtime::Repeat),
            StdIterator::RepeatN => one(Runtime::RepeatN),
            StdIterator::Chain => one(Runtime::ChainIter),
            StdIterator::Zip => match arguments.first()? {
                Type::Tuple(parts) if let [left, right] = parts.as_slice() => {
                    Some(Runtime::ZipIter.ty(vec![
                        self.swift_type(left, span)?,
                        self.swift_type(right, span)?,
                    ]))
                }
                Type::Unit
                | Type::Never
                | Type::Bool
                | Type::Char
                | Type::Str
                | Type::Int(_)
                | Type::Float(_)
                | Type::Reference { .. }
                | Type::Tuple(_)
                | Type::Array { .. }
                | Type::Slice(_)
                | Type::TraitObject(_)
                | Type::Adt(..)
                | Type::Std(..)
                | Type::Parameter(_)
                | Type::Projection { .. }
                | Type::Function { .. }
                | Type::Host(_) => None,
            },
            StdIterator::Cloned => one(Runtime::ClonedIter),
            // A path's iterators are the runtime's classes, which say what is left of the path.
            StdIterator::PathComponents => Some(Runtime::PathComponents.ty(Vec::new())),
            StdIterator::PathIter => Some(Runtime::PathIter.ty(Vec::new())),
            StdIterator::PathAncestors => Some(Runtime::PathAncestors.ty(Vec::new())),
            // The environment's are the runtime's classes, which say what they have left.
            StdIterator::Args => Some(Runtime::EnvArgs.ty(Vec::new())),
            StdIterator::ArgsOs => Some(Runtime::EnvArgsOs.ty(Vec::new())),
            StdIterator::Vars => Some(Runtime::EnvVars.ty(Vec::new())),
            StdIterator::VarsOs => Some(Runtime::EnvVarsOs.ty(Vec::new())),
            StdIterator::SplitPaths => Some(Runtime::SplitPaths.ty(Vec::new())),
            StdIterator::ReadDir => Some(Runtime::FsReadDir.ty(Vec::new())),
            StdIterator::Copied => one(Runtime::CopiedIter),
            // Generic at the reader it holds.
            StdIterator::IoBytes => Some(Runtime::Reading(Reading::IoBytes).ty(vec![source()?])),
            StdIterator::IoLines => Some(Runtime::Reading(Reading::IoLines).ty(vec![source()?])),
            StdIterator::IoSplit => Some(Runtime::Reading(Reading::IoSplit).ty(vec![source()?])),
            StdIterator::Cycle
            | StdIterator::MapWhile
            | StdIterator::Scan
            | StdIterator::FromFn
            | StdIterator::Successors
            | StdIterator::FlatMap
            | StdIterator::Flatten
            | StdIterator::Owning(Owner::Result | Owner::VecDeque | Owner::BinaryHeap)
            | StdIterator::Borrowing(_)
            | StdIterator::HashDrain
            | StdIterator::BTreeSetRange
            | StdIterator::StrPieces
            | StdIterator::SlicePieces
            | StdIterator::SlicePiecesMut
            | StdIterator::HashSetDifference
            | StdIterator::HashSetIntersection
            | StdIterator::HashSetUnion
            | StdIterator::HashSetSymmetricDifference
            | StdIterator::BTreeSetDifference
            | StdIterator::BTreeSetIntersection
            | StdIterator::BTreeSetUnion
            | StdIterator::BTreeSetSymmetricDifference
            | StdIterator::StrEscapeDebug
            | StdIterator::Owning(Owner::BTreeSet | Owner::HashSet)
            | StdIterator::Draining(_)
            | StdIterator::EncodeUtf16
            | StdIterator::CharEscapeDefault
            | StdIterator::CharEscapeUnicode
            | StdIterator::StrEscapeDefault
            | StdIterator::StrEscapeUnicode
            | StdIterator::DecodeUtf16
            | StdIterator::EscapeAscii
            | StdIterator::Utf8Chunks
            | StdIterator::CStrBytes
            | StdIterator::ChunkBy
            | StdIterator::ChunkByMut
            | StdIterator::OnceWith
            | StdIterator::RepeatWith => None,
        }
    }
}
