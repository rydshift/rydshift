//! The Swift type of each standard iterator the runtime holds as a class of its own, and what
//! code may ask of an iterator it makes the runtime's.

use rydshift_ir::std_item::StdType;
use rydshift_ir::std_item::iterator_type::{Owner, StdIterator};
use rydshift_ir::std_item::proc_macro::ProcMacroType;
use rydshift_ir::types::{IntType, Ty, Type, Tys};

use super::stepped;

use crate::SwiftCodegen;
use crate::runtime::{CommandIterator, FsName, Reading, Runtime};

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
            | Type::RawPointer { .. }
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
            | Type::RawPointer { .. }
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
        StdIterator::ReadDir => none(Runtime::Fs(FsName::ReadDir)),
        StdIterator::CommandArgs => none(Runtime::CommandIterator(CommandIterator::Args)),
        StdIterator::CommandEnvs => none(Runtime::CommandIterator(CommandIterator::Envs)),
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
        | StdIterator::Extracting(_)
        | StdIterator::OnceWith
        | StdIterator::RepeatWith => None,
    }
}

/// What `ty` yields, where it is an iterator of the standard library's: an adapter, a source, a
/// slice's or a string's, or a range of integers, which is its own.
pub(crate) fn yielded(ty: &Type) -> Option<Type> {
    // A `dyn Iterator` is the runtime's iterator of its items.
    if let Type::TraitObject(object) = ty {
        return object.iterator_item().cloned();
    }
    let Type::Std(std_type, arguments) = ty else {
        return None;
    };
    let first = arguments.first();
    match std_type {
        StdType::Iterated(_) | StdType::Iterator | StdType::Peekable => first.cloned(),
        StdType::SliceIter => first.map(|element| Type::Reference {
            mutable: false,
            pointee: Ty::new(element.clone()),
        }),
        StdType::SliceIterMut => first.map(|element| Type::Reference {
            mutable: true,
            pointee: Ty::new(element.clone()),
        }),
        StdType::Chars | StdType::CharToLowercase | StdType::CharToUppercase => Some(Type::Char),
        StdType::CharIndices => Some(Type::Tuple(Tys::new(vec![
            Type::Int(IntType::Usize),
            Type::Char,
        ]))),
        StdType::Bytes => Some(Type::Int(IntType::U8)),
        // The trees of a stream, of which there are none.
        StdType::ProcMacro(ProcMacroType::TokenStreamIntoIter) => Some(Type::Std(
            StdType::ProcMacro(ProcMacroType::TokenTree),
            Tys::new(Vec::new()),
        )),
        StdType::Lines | StdType::StrSplit | StdType::SplitWhitespace => Some(Type::Reference {
            mutable: false,
            pointee: Ty::new(Type::Str),
        }),
        StdType::Windows | StdType::Chunks => first.map(|element| Type::Reference {
            mutable: false,
            pointee: Ty::new(Type::Slice(Ty::new(element.clone()))),
        }),
        StdType::OptionIter => first.map(|payload| Type::Reference {
            mutable: false,
            pointee: Ty::new(payload.clone()),
        }),
        StdType::VecSplice => first.cloned(),
        StdType::Range | StdType::RangeInclusive | StdType::RangeFrom => {
            first.filter(|bound| stepped(bound)).cloned()
        }
        // A map's iterators borrow its keys and values, or give them up.
        StdType::HashMapIter | StdType::BTreeMapRange => {
            Some(Type::Tuple(arguments.iter().take(2).map(lent).collect()))
        }
        StdType::HashMapIntoIter => Some(Type::Tuple(arguments.iter().take(2).cloned().collect())),
        StdType::MapKeys => first.map(lent),
        StdType::MapIntoKeys => first.cloned(),
        StdType::MapValues => arguments.get(1).map(lent),
        StdType::MapIntoValues => arguments.get(1).cloned(),
        StdType::Option
        | StdType::Result
        | StdType::ControlFlow
        | StdType::String
        | StdType::Vec
        | StdType::Box
        | StdType::Rc
        | StdType::Weak
        | StdType::Mutex
        | StdType::MutexGuard
        | StdType::RwLock
        | StdType::RwLockReadGuard
        | StdType::RwLockWriteGuard
        | StdType::PoisonError
        | StdType::TryLockError
        | StdType::IpAddr
        | StdType::Ipv4Addr
        | StdType::Ipv6Addr
        | StdType::SocketAddr
        | StdType::SocketAddrV4
        | StdType::SocketAddrV6
        | StdType::AddrParseError
        | StdType::TryReserveError
        | StdType::Path(_)
        | StdType::CStr(_)
        | StdType::Env(_)
        | StdType::Fs(_)
        | StdType::Process(_)
        | StdType::IntoInnerError
        | StdType::WriterPanicked
        | StdType::IoSlice
        | StdType::IoSliceMut
        | StdType::BorrowedBuf
        | StdType::BorrowedCursor
        | StdType::Stdout
        | StdType::StdoutLock
        | StdType::Stdin
        | StdType::StdinLock
        | StdType::Stderr
        | StdType::StderrLock
        | StdType::Instant
        | StdType::SystemTime
        | StdType::SystemTimeError
        | StdType::DefaultHasher
        | StdType::RandomState
        | StdType::BuildHasherDefault
        | StdType::Cell
        | StdType::RefCell
        | StdType::OnceCell
        | StdType::OnceLock
        | StdType::LazyCell
        | StdType::LazyLock
        | StdType::Ref
        | StdType::RefMut
        | StdType::MaybeUninit
        | StdType::ManuallyDrop
        | StdType::UnsafeCell
        | StdType::Assume
        | StdType::ExitCode
        | StdType::FmtArguments
        | StdType::FmtArgument
        | StdType::ParseIntError
        | StdType::BorrowError
        | StdType::BorrowMutError
        | StdType::Utf8Error
        | StdType::FromUtf8Error
        | StdType::TryFromIntError
        | StdType::TryFromCharError
        | StdType::CharTryFromError
        | StdType::TryFromSliceError
        | StdType::Duration
        | StdType::ParseFloatError
        | StdType::ParseBoolError
        | StdType::ParseCharError
        | StdType::DecodeUtf16Error
        | StdType::Utf8Chunk
        | StdType::FpCategory
        | StdType::IntErrorKind
        | StdType::Once
        | StdType::OnceState
        | StdType::ProcMacro(
            ProcMacroType::TokenStream
            | ProcMacroType::Delimiter
            | ProcMacroType::Spacing
            | ProcMacroType::ExpandError
            | ProcMacroType::Span
            | ProcMacroType::Group
            | ProcMacroType::Punct
            | ProcMacroType::Ident
            | ProcMacroType::Literal
            | ProcMacroType::TokenTree
            | ProcMacroType::LexError,
        )
        | StdType::Ordering
        | StdType::Alignment
        | StdType::AssertKind
        | StdType::RangeFull
        | StdType::PhantomData
        | StdType::Future
        | StdType::Context
        | StdType::ContextBuilder
        | StdType::Waker
        | StdType::LocalWaker
        | StdType::RawWaker
        | StdType::RawWakerVTable
        | StdType::Poll
        | StdType::Bound
        | StdType::Cow
        | StdType::RangeView
        | StdType::Pin
        | StdType::FmtError
        | StdType::Formatter
        | StdType::Layout
        | StdType::LayoutError
        | StdType::DebugStruct
        | StdType::DebugTuple
        | StdType::DebugList
        | StdType::DebugSet
        | StdType::DebugMap
        | StdType::HashMap
        | StdType::HashSet
        | StdType::BTreeMap
        | StdType::BTreeSet
        | StdType::VecDeque
        | StdType::LinkedList
        | StdType::BinaryHeap
        | StdType::PeekMut
        | StdType::Reverse
        | StdType::Wrapping
        | StdType::Saturating
        | StdType::AssertUnwindSafe
        | StdType::HashEntry(_)
        | StdType::BTreeEntry(_)
        | StdType::RangeTo
        | StdType::RangeToInclusive
        | StdType::TypeId
        | StdType::Discriminant
        | StdType::NonZero
        | StdType::JoinHandle
        | StdType::ScopedJoinHandle
        | StdType::ThreadScope
        | StdType::ThreadBuilder
        | StdType::Thread
        | StdType::ThreadId
        | StdType::LocalKey
        | StdType::Condvar
        | StdType::WaitTimeoutResult
        | StdType::Barrier
        | StdType::BarrierWaitResult
        | StdType::Cursor
        | StdType::SeekFrom
        | StdType::IoEmpty
        | StdType::IoRepeat
        | StdType::IoSink
        | StdType::IoTake
        | StdType::BufReader
        | StdType::BufWriter
        | StdType::LineWriter
        | StdType::IoChain
        | StdType::Sender
        | StdType::SyncSender
        | StdType::Receiver
        | StdType::SendError
        | StdType::TrySendError
        | StdType::RecvError
        | StdType::TryRecvError
        | StdType::RecvTimeoutError
        | StdType::Atomic
        | StdType::AtomicOrdering
        | StdType::Ipv6MulticastScope
        | StdType::IoErrorKind
        | StdType::IoError
        | StdType::AccessError
        | StdType::PanicHookInfo
        | StdType::PanicLocation => None,
    }
}

/// A shared borrow of `part`, as a map's iterator lends it.
fn lent(part: &Type) -> Type {
    Type::Reference {
        mutable: false,
        pointee: Ty::new(part.clone()),
    }
}
