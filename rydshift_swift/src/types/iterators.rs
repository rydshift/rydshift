//! The Swift type of each standard iterator the runtime holds as a class of its own, and what
//! code may ask of an iterator it makes the runtime's.

use rydshift_ir::std_item::StdType;
use rydshift_ir::std_item::iterator_type::{Owner, StdIterator};
use rydshift_ir::types::Type;

use super::yielded;
use crate::SwiftCodegen;
use crate::runtime::{Reading, Runtime};

/// What code may ask of an iterator once it is the runtime's.
#[derive(Clone, Copy)]
pub(crate) enum Asked {
    /// Whatever its type's impls give: code still names its type, and a later call may ask it
    /// to step from the back or say its length.
    ByType,
    /// Only what the traits of the trait object it becomes give.
    ByObject,
}

/// The runtime class that holds an iterator of the standard library's, and the types it is generic
/// at: what it yields, or what its sources yield.
pub(crate) struct IteratorClass {
    pub(crate) runtime: Runtime,
    pub(crate) parts: Vec<Type>,
}

impl IteratorClass {
    fn of(runtime: Runtime, parts: &[&Type]) -> Self {
        IteratorClass {
            runtime,
            parts: parts.iter().map(|part| (*part).clone()).collect(),
        }
    }
}

impl SwiftCodegen<'_> {
    /// The runtime class that holds `ty`, where it is an iterator of the standard library's held
    /// as a class generic at what it yields or at what its sources yield, or an object of an
    /// iterator trait, which is the runtime's `Iter`. A `char`'s and a string's own iterators,
    /// which yield what no closure is, come before it.
    pub(crate) fn iterator_class(&self, ty: &Type) -> Option<IteratorClass> {
        if let Type::TraitObject(object) = ty {
            return object
                .iterator_item()
                .map(|item| IteratorClass::of(Runtime::Iter, &[item]));
        }
        let Type::Std(standard, arguments) = ty else {
            return None;
        };
        let item = yielded(ty)?;
        let elements = matches!(
            standard,
            StdType::SliceIter | StdType::SliceIterMut | StdType::Bytes | StdType::OptionIter
        );
        Some(if elements {
            IteratorClass::of(Runtime::Elements, &[&item])
        } else if *standard == StdType::Peekable {
            IteratorClass::of(Runtime::Peekable, &[&item])
        } else if let StdType::Iterated(kind) = standard
            && let Some(class) = precise_iterator_class(*kind, arguments)
        {
            class
        } else {
            IteratorClass::of(Runtime::Iter, &[&item])
        })
    }
}

/// The runtime class that holds a standard iterator of `kind` whose items and sources are
/// `arguments`, where its `Debug` or its own methods read it as that class, not an `Iter`.
fn precise_iterator_class(kind: StdIterator, arguments: &[Type]) -> Option<IteratorClass> {
    let item = arguments.first()?;
    let source = arguments.get(1);
    let one = |runtime: Runtime| Some(IteratorClass::of(runtime, &[item]));
    let none = |runtime: Runtime| Some(IteratorClass::of(runtime, &[]));
    match kind {
        StdIterator::Owning(Owner::Vec | Owner::Array | Owner::Option | Owner::LinkedList)
        | StdIterator::Once
        | StdIterator::Empty => one(Runtime::Elements),
        StdIterator::Map => Some(IteratorClass::of(Runtime::MapIter, &[source?, item])),
        StdIterator::Filter => one(Runtime::FilterIter),
        StdIterator::FilterMap => Some(IteratorClass::of(Runtime::FilterMapIter, &[source?, item])),
        StdIterator::Enumerate => match item {
            Type::Tuple(parts) if let [_, source_item] = parts.as_slice() => {
                Some(IteratorClass::of(Runtime::EnumerateIter, &[source_item]))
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
        StdIterator::Zip => match item {
            Type::Tuple(parts) if let [left, right] = parts.as_slice() => {
                Some(IteratorClass::of(Runtime::ZipIter, &[left, right]))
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
        StdIterator::PathComponents => none(Runtime::PathComponents),
        StdIterator::PathIter => none(Runtime::PathIter),
        StdIterator::PathAncestors => none(Runtime::PathAncestors),
        // The environment's are the runtime's classes, which say what they have left.
        StdIterator::Args => none(Runtime::EnvArgs),
        StdIterator::ArgsOs => none(Runtime::EnvArgsOs),
        StdIterator::Vars => none(Runtime::EnvVars),
        StdIterator::VarsOs => none(Runtime::EnvVarsOs),
        StdIterator::SplitPaths => none(Runtime::SplitPaths),
        StdIterator::ReadDir => none(Runtime::FsReadDir),
        StdIterator::Copied => one(Runtime::CopiedIter),
        // Generic at the reader it holds.
        StdIterator::IoBytes => Some(IteratorClass::of(
            Runtime::Reading(Reading::IoBytes),
            &[source?],
        )),
        StdIterator::IoLines => Some(IteratorClass::of(
            Runtime::Reading(Reading::IoLines),
            &[source?],
        )),
        StdIterator::IoSplit => Some(IteratorClass::of(
            Runtime::Reading(Reading::IoSplit),
            &[source?],
        )),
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
        | StdIterator::AsciiEscapeDefault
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
