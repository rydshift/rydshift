//! The standard library's iterators as the runtime's `Iter`.

use oxc_ast::ast::TSType;
use rydshift_ir::std_item::StdType;
use rydshift_ir::std_item::iterator_type::StdIterator;
use rydshift_ir::std_item::proc_macro::ProcMacroType;
use rydshift_ir::types::{IntType, Ty, Type};

use super::super::TsCodegen;
use super::super::runtime::types::RuntimeType;
use crate::decisions::IntegerHolding;

impl<'a> TsCodegen<'_, 'a> {
    /// The runtime and program item types where an exact-mode pointer integer crosses while an
    /// iterator yields it. `None` where the item needs no crossing.
    pub(crate) fn crossed_item_types(&self, item: &Type) -> Option<(TSType<'a>, TSType<'a>)> {
        if self.program.integers != IntegerHolding::Exact {
            return None;
        }
        let runtime = item.replaced(&|part| match part {
            Type::Int(IntType::Isize) => Some(Type::Int(IntType::I32)),
            Type::Int(IntType::Usize) => Some(Type::Int(IntType::U32)),
            Type::Int(
                IntType::I8
                | IntType::I16
                | IntType::I32
                | IntType::I64
                | IntType::I128
                | IntType::U8
                | IntType::U16
                | IntType::U32
                | IntType::U64
                | IntType::U128,
            )
            | Type::Unit
            | Type::Never
            | Type::Bool
            | Type::Char
            | Type::Str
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
            | Type::Std(..)
            | Type::Parameter(_)
            | Type::Projection { .. } => None,
        });
        (runtime != *item).then(|| (self.compile_type(&runtime), self.compile_type(item)))
    }

    /// Whether the program holds the standard iterator `ty` as a mapping of the runtime's own,
    /// whose items cross out of the runtime as it yields them.
    pub(crate) fn crossed_iterator(&self, ty: &Type) -> bool {
        // A value the runtime still holds is its own iterator, which crosses once it leaves.
        if self.program.integers != IntegerHolding::Exact || self.runtime_held.get() {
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
        // A part a map lends, which is its `Ref` where the crate reads the addresses of its type.
        let lent = |index: usize| {
            arguments.get(index).map_or_else(
                || js.ty_never(),
                |part| {
                    self.compile_type(&Type::Reference {
                        mutable: false,
                        pointee: Ty::new(part.clone()),
                    })
                },
            )
        };
        Some(match std_type {
            StdType::SliceIter
            | StdType::OptionIter
            | StdType::Iterator
            | StdType::Iterated(_)
            | StdType::VecSplice
            | StdType::Peekable
            | StdType::MapIntoKeys => part(0),
            StdType::MapKeys => lent(0),
            // Each item is a slice of the elements.
            StdType::Windows | StdType::Chunks => js.ty_array(part(0)),
            StdType::SliceIterMut => arguments.first().map_or_else(
                || js.ty_never(),
                |element| {
                    self.compile_type(&Type::Reference {
                        mutable: true,
                        pointee: Ty::new(element.clone()),
                    })
                },
            ),
            StdType::CharIndices => {
                let offset = match self.program.integers {
                    IntegerHolding::Exact => js.ty_union(vec![js.ty_number(), js.ty_bigint()]),
                    IntegerHolding::Number => js.ty_number(),
                    IntegerHolding::Bigint => js.ty_bigint(),
                };
                js.ty_tuple(vec![offset, js.ty_string()])
            }
            StdType::Bytes => js.ty_number(),
            // The trees of a stream, of which there are none.
            StdType::ProcMacro(ProcMacroType::TokenStreamIntoIter) => js.ty_never(),
            // A search of text the crate reads the addresses of gives each piece where it lies.
            StdType::StrSplit | StdType::SplitWhitespace | StdType::Lines
                if self.places_pieces() =>
            {
                self.compile_type(&Type::Reference {
                    mutable: false,
                    pointee: Ty::new(Type::Str),
                })
            }
            StdType::Chars | StdType::StrSplit | StdType::SplitWhitespace | StdType::Lines => {
                js.ty_string()
            }
            StdType::HashMapIntoIter => js.ty_tuple(vec![part(0), part(1)]),
            StdType::HashMapIter | StdType::BTreeMapRange => js.ty_tuple(vec![lent(0), lent(1)]),
            StdType::MapValues => lent(1),
            StdType::MapIntoValues => part(1),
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
            | StdType::ContextBuilder
            | StdType::Waker
            | StdType::LocalWaker
            | StdType::RawWaker
            | StdType::RawWakerVTable
            | StdType::RangeView
            | StdType::Poll
            | StdType::Bound
            | StdType::Cow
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
            | StdType::Ipv6MulticastScope
            | StdType::Path(_)
            | StdType::CStr(_)
            | StdType::Env(_)
            | StdType::Fs(_)
            | StdType::Process(_)
            | StdType::ProcMacro(_)
            | StdType::Once
            | StdType::OnceState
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
            | StdType::IoSlice
            | StdType::IoSliceMut
            | StdType::BorrowedBuf
            | StdType::BorrowedCursor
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
            StdType::BTreeMapRange => RuntimeType::UncountedIter,
            StdType::StrSplit | StdType::SplitWhitespace | StdType::Lines => RuntimeType::Iter,
            StdType::VecSplice => RuntimeType::SpliceIter,
            StdType::ProcMacro(ProcMacroType::TokenStreamIntoIter) => RuntimeType::Iter,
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
            | StdType::ContextBuilder
            | StdType::Waker
            | StdType::LocalWaker
            | StdType::RawWaker
            | StdType::RawWakerVTable
            | StdType::RangeView
            | StdType::Poll
            | StdType::Bound
            | StdType::Cow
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
            | StdType::Ipv6MulticastScope
            | StdType::Path(_)
            | StdType::CStr(_)
            | StdType::Env(_)
            | StdType::Fs(_)
            | StdType::Process(_)
            | StdType::ProcMacro(_)
            | StdType::Once
            | StdType::OnceState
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
            | StdType::IoSlice
            | StdType::IoSliceMut
            | StdType::BorrowedBuf
            | StdType::BorrowedCursor
            | StdType::IoChain
            | StdType::AccessError
            | StdType::PanicHookInfo
            | StdType::PanicLocation => RuntimeType::Iter,
            StdType::Peekable => RuntimeType::Peekable,
        };
        self.runtime_type_with_arguments(class, vec![item])
    }
}
