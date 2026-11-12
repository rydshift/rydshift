//! The standard library's iterators as the runtime's `Iter`.

use oxc_ast::ast::TSType;
use rydshift_ir::std_item::StdType;
use rydshift_ir::std_item::iterator_type::StdIterator;
use rydshift_ir::types::Type;

use super::super::TsCodegen;
use super::super::runtime::RuntimeType;
use crate::decisions::IntegerHolding;

impl<'a> TsCodegen<'_, 'a> {
    /// The runtime and program item types where an exact-mode pointer integer crosses while an
    /// iterator yields it. `None` where the item needs no crossing.
    pub(crate) fn crossed_item_types(&self, item: &Type) -> Option<(TSType<'a>, TSType<'a>)> {
        if self.program.integers != IntegerHolding::Exact {
            return None;
        }
        let runtime = item.replaced(&|part| match part {
            Type::Int(rydshift_ir::types::IntType::Isize) => {
                Some(Type::Int(rydshift_ir::types::IntType::I32))
            }
            Type::Int(rydshift_ir::types::IntType::Usize) => {
                Some(Type::Int(rydshift_ir::types::IntType::U32))
            }
            _ => None,
        });
        (runtime != *item).then(|| (self.compile_type(&runtime), self.compile_type(item)))
    }

    /// Whether the program holds the standard iterator `ty` as a mapping of the runtime's own,
    /// whose items cross out of the runtime as it yields them.
    pub(crate) fn crossed_iterator(&self, ty: &Type) -> bool {
        if self.program.integers != IntegerHolding::Exact {
            return false;
        }
        let Type::Std(std_type, arguments) = ty.peel_references() else {
            return false;
        };
        *std_type == StdType::CharIndices
            || *std_type == StdType::Iterated(StdIterator::Enumerate)
            || (*std_type == StdType::Iterated(StdIterator::StrPieces)
                && arguments
                    .first()
                    .and_then(|item| self.crossed_item_types(item))
                    .is_some())
    }

    /// What a standard iterator of type `ty` yields, as the runtime's `Iter` is given it. None
    /// for a type that is not one the runtime holds as an `Iter` of its own.
    pub(crate) fn iterated(&self, ty: &Type) -> Option<TSType<'a>> {
        let js = &self.js;
        let Type::Std(std_type, arguments) = ty.peel_references() else {
            return None;
        };
        let part = |index: usize| {
            arguments
                .get(index)
                .map_or_else(|| js.ty_never(), |part| self.compile_type(part))
        };
        Some(match std_type {
            StdType::SliceIter
            | StdType::OptionIter
            | StdType::Iterator
            | StdType::Iterated(_)
            | StdType::VecSplice
            | StdType::Peekable
            | StdType::MapKeys
            | StdType::MapIntoKeys => part(0),
            // Each item is a slice of the elements.
            StdType::Windows | StdType::Chunks => js.ty_array(part(0)),
            StdType::SliceIterMut => {
                self.runtime_type_with_arguments(RuntimeType::Ref, vec![part(0)])
            }
            StdType::CharIndices => {
                let offset = match self.program.integers {
                    IntegerHolding::Exact => js.ty_union(vec![js.ty_number(), js.ty_bigint()]),
                    IntegerHolding::Number => js.ty_number(),
                    IntegerHolding::Bigint => js.ty_bigint(),
                };
                js.ty_tuple(vec![offset, js.ty_string()])
            }
            StdType::Bytes => js.ty_number(),
            StdType::Chars | StdType::StrSplit | StdType::SplitWhitespace | StdType::Lines => {
                js.ty_string()
            }
            StdType::HashMapIntoIter | StdType::HashMapIter | StdType::BTreeMapRange => {
                js.ty_tuple(vec![part(0), part(1)])
            }
            StdType::MapValues | StdType::MapIntoValues => part(1),
            StdType::Option
            | StdType::Result
            | StdType::ControlFlow
            | StdType::String
            | StdType::Vec
            | StdType::RangeInclusive
            | StdType::Range
            | StdType::RangeFrom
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
            | StdType::Stdout
            | StdType::StdoutLock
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
            | StdType::Utf8Error
            | StdType::FromUtf8Error
            | StdType::TryFromIntError
            | StdType::TryFromCharError
            | StdType::CharTryFromError
            | StdType::Duration
            | StdType::ParseFloatError
            | StdType::ParseBoolError
            | StdType::ParseCharError
            | StdType::FpCategory
            | StdType::Ordering
            | StdType::TypeId
            | StdType::Discriminant
            | StdType::NonZero
            | StdType::Alignment
            | StdType::AssertKind
            | StdType::CharToLowercase
            | StdType::CharToUppercase
            | StdType::RangeFull
            | StdType::PhantomData
            | StdType::Future
            | StdType::Context
            | StdType::Waker
            | StdType::RangeView
            | StdType::Poll
            | StdType::Bound
            | StdType::Cow
            | StdType::Pin
            | StdType::FmtError
            | StdType::Formatter
            | StdType::Layout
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
            | StdType::BinaryHeap
            | StdType::Reverse
            | StdType::AssertUnwindSafe
            | StdType::HashEntry(_)
            | StdType::BTreeEntry(_)
            | StdType::RangeTo
            | StdType::RangeToInclusive
            | StdType::PeekMut
            | StdType::Wrapping
            | StdType::Saturating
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
            | StdType::Sender
            | StdType::SyncSender
            | StdType::Receiver
            | StdType::SendError
            | StdType::TrySendError
            | StdType::RecvError
            | StdType::BorrowError
            | StdType::BorrowMutError
            | StdType::TryRecvError
            | StdType::RecvTimeoutError
            | StdType::Atomic
            | StdType::AtomicOrdering
            | StdType::IoError
            | StdType::IoErrorKind
            | StdType::Cursor
            | StdType::SeekFrom
            | StdType::IoEmpty
            | StdType::IoRepeat
            | StdType::IoSink
            | StdType::IoTake
            | StdType::BufReader
            | StdType::BufWriter
            | StdType::LineWriter
            | StdType::IntoInnerError
            | StdType::WriterPanicked
            | StdType::IoChain
            | StdType::AccessError
            | StdType::PanicHookInfo
            | StdType::PanicLocation => return None,
        })
    }

    /// The runtime's class a standard iterator of type `ty` is, typed by what it holds.
    pub(super) fn iterator_type(&self, ty: &Type) -> TSType<'a> {
        let js = &self.js;
        let item = self.iterated(ty).unwrap_or_else(|| js.ty_never());
        let Type::Std(std_type, arguments) = ty.peel_references() else {
            return self.runtime_type_with_arguments(RuntimeType::Iter, vec![item]);
        };
        let class = match std_type {
            StdType::SliceIter
            | StdType::SliceIterMut
            | StdType::OptionIter
            | StdType::Windows
            | StdType::Chunks
            | StdType::Bytes
            | StdType::HashMapIntoIter
            | StdType::HashMapIter
            | StdType::MapValues
            | StdType::MapKeys => RuntimeType::ArrayIter,
            StdType::CharIndices if self.crossed_iterator(ty) => {
                let source = js.ty_tuple(vec![js.ty_number(), js.ty_string()]);
                return self.runtime_type_with_arguments(RuntimeType::MapIter, vec![source, item]);
            }
            StdType::Chars | StdType::CharIndices => RuntimeType::TextIter,
            StdType::StrSplit
            | StdType::SplitWhitespace
            | StdType::Lines
            | StdType::BTreeMapRange => RuntimeType::UncountedIter,
            StdType::VecSplice => RuntimeType::SpliceIter,
            StdType::Iterated(kind) => return self.iterated_type(*kind, arguments),
            StdType::Iterator
            | StdType::MapIntoKeys
            | StdType::MapIntoValues
            | StdType::Option
            | StdType::Result
            | StdType::ControlFlow
            | StdType::String
            | StdType::Vec
            | StdType::RangeInclusive
            | StdType::Range
            | StdType::RangeFrom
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
            | StdType::Stdout
            | StdType::StdoutLock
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
            | StdType::Utf8Error
            | StdType::FromUtf8Error
            | StdType::TryFromIntError
            | StdType::TryFromCharError
            | StdType::CharTryFromError
            | StdType::Duration
            | StdType::ParseFloatError
            | StdType::ParseBoolError
            | StdType::ParseCharError
            | StdType::FpCategory
            | StdType::Ordering
            | StdType::TypeId
            | StdType::Discriminant
            | StdType::NonZero
            | StdType::Alignment
            | StdType::AssertKind
            | StdType::CharToLowercase
            | StdType::CharToUppercase
            | StdType::RangeFull
            | StdType::PhantomData
            | StdType::Future
            | StdType::Context
            | StdType::Waker
            | StdType::RangeView
            | StdType::Poll
            | StdType::Bound
            | StdType::Cow
            | StdType::Pin
            | StdType::FmtError
            | StdType::Formatter
            | StdType::Layout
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
            | StdType::BinaryHeap
            | StdType::Reverse
            | StdType::AssertUnwindSafe
            | StdType::HashEntry(_)
            | StdType::BTreeEntry(_)
            | StdType::RangeTo
            | StdType::RangeToInclusive
            | StdType::PeekMut
            | StdType::Wrapping
            | StdType::Saturating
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
            | StdType::Sender
            | StdType::SyncSender
            | StdType::Receiver
            | StdType::SendError
            | StdType::TrySendError
            | StdType::RecvError
            | StdType::BorrowError
            | StdType::BorrowMutError
            | StdType::TryRecvError
            | StdType::RecvTimeoutError
            | StdType::Atomic
            | StdType::AtomicOrdering
            | StdType::IoError
            | StdType::IoErrorKind
            | StdType::Cursor
            | StdType::SeekFrom
            | StdType::IoEmpty
            | StdType::IoRepeat
            | StdType::IoSink
            | StdType::IoTake
            | StdType::BufReader
            | StdType::BufWriter
            | StdType::LineWriter
            | StdType::IntoInnerError
            | StdType::WriterPanicked
            | StdType::IoChain
            | StdType::AccessError
            | StdType::PanicHookInfo
            | StdType::PanicLocation => RuntimeType::Iter,
            StdType::Peekable => RuntimeType::Peekable,
        };
        self.runtime_type_with_arguments(class, vec![item])
    }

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
            | StdIterator::Owning(_)
            | StdIterator::Borrowing(_) => (RuntimeType::ArrayIter, vec![item]),
            StdIterator::HashDrain => (RuntimeType::HashDrain, vec![item]),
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
            StdIterator::BTreeSetRange | StdIterator::StrPieces => {
                (RuntimeType::UncountedIter, vec![item])
            }
            StdIterator::BTreeSetDifference => (RuntimeType::BTreeSetDifference, vec![item]),
            StdIterator::BTreeSetIntersection => (RuntimeType::BTreeSetIntersection, vec![item]),
            StdIterator::BTreeSetUnion => (RuntimeType::BTreeSetUnion, vec![item]),
            StdIterator::BTreeSetSymmetricDifference => {
                (RuntimeType::BTreeSetSymmetricDifference, vec![item])
            }
            // Each character escaped by a function of the runtime's, which gives an iterable.
            StdIterator::StrEscapeDebug => (
                RuntimeType::FlatMapIter,
                vec![
                    js.ty_string(),
                    js.ty_ref("Iterable", vec![js.ty_string()]),
                    js.ty_string(),
                ],
            ),
        }
    }
}
