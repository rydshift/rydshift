//! The runtime namespace a type of the standard library's nested records are reached through.

use super::super::super::runtime::RuntimeValue;
use rydshift_ir::std_item::StdType;

pub(super) fn nested_std_namespace(std_type: StdType) -> Option<RuntimeValue> {
    Some(match std_type {
        StdType::Option => RuntimeValue::Option,
        StdType::Result | StdType::ControlFlow => RuntimeValue::Result,
        StdType::Reverse => RuntimeValue::Reverse,
        StdType::AssertUnwindSafe => RuntimeValue::AssertUnwindSafe,
        StdType::Poll => RuntimeValue::Poll,
        StdType::Bound => RuntimeValue::Bound,
        StdType::Cow => RuntimeValue::Cow,
        StdType::Pin => RuntimeValue::Pin,
        StdType::Weak => RuntimeValue::Weak,
        StdType::HashMap => RuntimeValue::HashMap,
        StdType::HashSet => RuntimeValue::HashSet,
        StdType::BTreeMap => RuntimeValue::BTreeMap,
        StdType::BTreeSet => RuntimeValue::BTreeSet,
        StdType::VecDeque => RuntimeValue::VecDeque,
        StdType::LinkedList => RuntimeValue::LinkedList,
        StdType::BinaryHeap => RuntimeValue::BinaryHeap,
        StdType::Range => RuntimeValue::Range,
        StdType::RangeInclusive => RuntimeValue::RangeInclusive,
        StdType::RangeFrom => RuntimeValue::RangeFrom,
        StdType::RangeTo => RuntimeValue::RangeTo,
        StdType::RangeToInclusive => RuntimeValue::RangeToInclusive,
        StdType::Rc => RuntimeValue::Rc,
        StdType::Cell => RuntimeValue::Cell,
        StdType::Atomic => RuntimeValue::Atomic,
        StdType::RefCell => RuntimeValue::RefCell,
        StdType::Cursor => RuntimeValue::Cursor,
        StdType::SeekFrom => RuntimeValue::SeekFrom,
        StdType::IoEmpty => RuntimeValue::IoEmpty,
        StdType::IoRepeat => RuntimeValue::IoRepeat,
        StdType::IoSink => RuntimeValue::IoSink,
        StdType::IoTake => RuntimeValue::IoTake,
        StdType::BufReader => RuntimeValue::BufReader,
        StdType::BufWriter => RuntimeValue::BufWriter,
        StdType::LineWriter => RuntimeValue::LineWriter,
        StdType::IntoInnerError => RuntimeValue::IntoInnerError,
        StdType::IoChain => RuntimeValue::IoChain,
        StdType::OnceCell => RuntimeValue::OnceCell,
        StdType::OnceLock => RuntimeValue::OnceLock,
        StdType::LazyCell => RuntimeValue::LazyCell,
        StdType::LazyLock => RuntimeValue::LazyLock,
        StdType::Ref => RuntimeValue::BorrowRef,
        StdType::RefMut => RuntimeValue::BorrowRefMut,
        StdType::Mutex => RuntimeValue::Mutex,
        StdType::MutexGuard => RuntimeValue::MutexGuard,
        StdType::PeekMut => RuntimeValue::PeekMut,
        StdType::RwLock => RuntimeValue::RwLock,
        StdType::RwLockReadGuard => RuntimeValue::RwLockReadGuard,
        StdType::RwLockWriteGuard => RuntimeValue::RwLockWriteGuard,
        StdType::ManuallyDrop => RuntimeValue::ManuallyDrop,
        StdType::UnsafeCell => RuntimeValue::UnsafeCell,
        StdType::FmtArguments => RuntimeValue::Fmt,
        StdType::PanicLocation => RuntimeValue::Location,
        StdType::Waker => RuntimeValue::Waker,
        StdType::LocalWaker => RuntimeValue::LocalWaker,
        StdType::ContextBuilder => RuntimeValue::ContextBuilder,
        StdType::RawWaker => RuntimeValue::RawWaker,
        StdType::RawWakerVTable => RuntimeValue::RawWakerVTable,
        StdType::String
        | StdType::Vec
        | StdType::SliceIter
        | StdType::SliceIterMut
        | StdType::OptionIter
        | StdType::Box
        | StdType::Duration
        | StdType::PoisonError
        | StdType::TryLockError
        | StdType::IpAddr
        | StdType::Ipv4Addr
        | StdType::Ipv6Addr
        | StdType::SocketAddr
        | StdType::SocketAddrV4
        | StdType::SocketAddrV6
        | StdType::AddrParseError
        | StdType::WriterPanicked
        | StdType::IoSlice
        | StdType::IoSliceMut
        | StdType::BorrowedBuf
        | StdType::BorrowedCursor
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
        | StdType::Once
        | StdType::OnceState
        | StdType::BuildHasherDefault
        | StdType::MaybeUninit
        | StdType::Assume
        | StdType::FmtArgument
        | StdType::ParseIntError
        | StdType::Utf8Error
        | StdType::FromUtf8Error
        | StdType::TryFromIntError
        | StdType::TryFromCharError
        | StdType::CharTryFromError
        | StdType::TryFromSliceError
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
        | StdType::Chars
        | StdType::CharToLowercase
        | StdType::CharToUppercase
        | StdType::RangeFull
        | StdType::ExitCode
        | StdType::PhantomData
        | StdType::Future
        | StdType::Context
        | StdType::RangeView
        | StdType::VecSplice
        | StdType::Windows
        | StdType::Chunks
        | StdType::CharIndices
        | StdType::Bytes
        | StdType::StrSplit
        | StdType::SplitWhitespace
        | StdType::Lines
        | StdType::FmtError
        | StdType::Formatter
        | StdType::Layout
        | StdType::LayoutError
        | StdType::DebugStruct
        | StdType::DebugTuple
        | StdType::DebugList
        | StdType::DebugSet
        | StdType::DebugMap
        | StdType::HashMapIntoIter
        | StdType::HashMapIter
        | StdType::MapValues
        | StdType::MapKeys
        | StdType::MapIntoKeys
        | StdType::MapIntoValues
        | StdType::Iterated(_)
        | StdType::BTreeMapRange
        | StdType::HashEntry(_)
        | StdType::BTreeEntry(_)
        | StdType::Peekable
        | StdType::Iterator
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
        | StdType::AtomicOrdering
        | StdType::Ipv6MulticastScope
        | StdType::Path(_)
        | StdType::CStr(_)
        | StdType::Env(_)
        | StdType::Fs(_)
        | StdType::Process(_)
        | StdType::ProcMacro(_)
        | StdType::IoError
        | StdType::IoErrorKind
        | StdType::AccessError
        | StdType::PanicHookInfo => return None,
    })
}
