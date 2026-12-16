//! Each type of the standard library by the definition path that names it.

use super::c_str::CStrType;
use super::env::EnvType;
use super::fs::FsType;
use super::path::PathType;
use super::proc_macro::ProcMacroType;
use super::process::ProcessType;
use super::{EntryVariant, StdType};

impl StdType {
    /// The type a definition path names.
    pub fn parse(path: &str) -> Option<Self> {
        Some(match path {
            "core::option::Option" => Self::Option,
            "core::result::Result" => Self::Result,
            "alloc::string::String" => Self::String,
            "core::any::TypeId" => Self::TypeId,
            "core::mem::Discriminant" => Self::Discriminant,
            "alloc::vec::Vec" => Self::Vec,
            "core::slice::iter::Iter" => Self::SliceIter,
            "core::slice::iter::IterMut" => Self::SliceIterMut,
            "core::option::Iter" => Self::OptionIter,
            "core::ops::range::RangeInclusive" => Self::RangeInclusive,
            "core::ops::range::Range" => Self::Range,
            "core::ops::range::RangeFrom" => Self::RangeFrom,
            "alloc::boxed::Box" => Self::Box,
            "alloc::rcs::rc::Rc" | "alloc::rcs::arc::Arc" => Self::Rc,
            "alloc::rcs::rc::Weak" | "alloc::rcs::arc::Weak" => Self::Weak,
            "std::sync::poison::mutex::Mutex" => Self::Mutex,
            "std::sync::poison::mutex::MutexGuard" => Self::MutexGuard,
            "std::sync::poison::rwlock::RwLock" => Self::RwLock,
            "std::sync::poison::rwlock::RwLockReadGuard" => Self::RwLockReadGuard,
            "std::sync::poison::rwlock::RwLockWriteGuard" => Self::RwLockWriteGuard,
            "std::sync::poison::PoisonError" => Self::PoisonError,
            "std::sync::poison::TryLockError" => Self::TryLockError,
            "std::thread::join_handle::JoinHandle" => Self::JoinHandle,
            "std::thread::scoped::ScopedJoinHandle" => Self::ScopedJoinHandle,
            "std::thread::scoped::Scope" => Self::ThreadScope,
            "std::thread::builder::Builder" => Self::ThreadBuilder,
            "std::thread::thread::Thread" => Self::Thread,
            "std::thread::id::ThreadId" => Self::ThreadId,
            "std::thread::local::LocalKey" => Self::LocalKey,
            "std::thread::local::AccessError" => Self::AccessError,
            "std::sync::poison::condvar::Condvar" => Self::Condvar,
            "std::sync::WaitTimeoutResult" => Self::WaitTimeoutResult,
            "std::sync::barrier::Barrier" => Self::Barrier,
            "std::sync::barrier::BarrierWaitResult" => Self::BarrierWaitResult,
            "std::sync::mpsc::Sender" => Self::Sender,
            "std::sync::mpsc::SyncSender" => Self::SyncSender,
            "std::sync::mpsc::Receiver" => Self::Receiver,
            "std::sync::mpsc::SendError" => Self::SendError,
            "std::sync::mpsc::TrySendError" => Self::TrySendError,
            "std::sync::mpsc::RecvError" => Self::RecvError,
            "std::sync::mpsc::TryRecvError" => Self::TryRecvError,
            "std::sync::mpsc::RecvTimeoutError" => Self::RecvTimeoutError,
            "core::sync::atomic::Atomic" => Self::Atomic,
            "core::sync::atomic::Ordering" => Self::AtomicOrdering,
            "core::io::error::Error" => Self::IoError,
            "core::io::error::ErrorKind" => Self::IoErrorKind,
            "core::io::cursor::Cursor" => Self::Cursor,
            "core::io::seek::SeekFrom" => Self::SeekFrom,
            "core::io::util::Empty" => Self::IoEmpty,
            "core::io::util::Repeat" => Self::IoRepeat,
            "core::io::util::Sink" => Self::IoSink,
            "core::io::util::Take" => Self::IoTake,
            "core::io::util::Chain" => Self::IoChain,
            "std::io::stdio::Stdout" => Self::Stdout,
            "std::io::stdio::StdoutLock" => Self::StdoutLock,
            "std::io::stdio::Stdin" => Self::Stdin,
            "std::io::stdio::StdinLock" => Self::StdinLock,
            "std::io::stdio::Stderr" => Self::Stderr,
            "std::io::stdio::StderrLock" => Self::StderrLock,
            "core::net::ip_addr::IpAddr" => Self::IpAddr,
            "core::net::ip_addr::Ipv4Addr" => Self::Ipv4Addr,
            "core::net::ip_addr::Ipv6Addr" => Self::Ipv6Addr,
            "core::net::socket_addr::SocketAddr" => Self::SocketAddr,
            "core::net::socket_addr::SocketAddrV4" => Self::SocketAddrV4,
            "core::net::socket_addr::SocketAddrV6" => Self::SocketAddrV6,
            "core::net::parser::AddrParseError" => Self::AddrParseError,
            "core::net::ip_addr::Ipv6MulticastScope" => Self::Ipv6MulticastScope,
            "alloc::collections::TryReserveError" => Self::TryReserveError,
            "alloc::io::buffered::bufreader::BufReader" => Self::BufReader,
            "alloc::io::buffered::bufwriter::BufWriter" => Self::BufWriter,
            "alloc::io::buffered::linewriter::LineWriter" => Self::LineWriter,
            "alloc::io::buffered::IntoInnerError" => Self::IntoInnerError,
            "alloc::io::buffered::bufwriter::WriterPanicked" => Self::WriterPanicked,
            "core::io::io_slice::IoSlice" => Self::IoSlice,
            "core::io::io_slice::IoSliceMut" => Self::IoSliceMut,
            "core::io::borrowed_buf::BorrowedBuf" => Self::BorrowedBuf,
            "core::io::borrowed_buf::BorrowedCursor" => Self::BorrowedCursor,
            "std::panic::PanicHookInfo" => Self::PanicHookInfo,
            "core::panic::location::Location" => Self::PanicLocation,
            "std::time::Instant" => Self::Instant,
            "std::time::SystemTime" => Self::SystemTime,
            "std::time::SystemTimeError" => Self::SystemTimeError,
            "std::hash::random::DefaultHasher" => Self::DefaultHasher,
            "std::hash::random::RandomState" => Self::RandomState,
            "core::hash::BuildHasherDefault" => Self::BuildHasherDefault,
            "core::cell::Cell" => Self::Cell,
            "core::cell::RefCell" => Self::RefCell,
            "core::cell::once::OnceCell" => Self::OnceCell,
            "std::sync::once_lock::OnceLock" => Self::OnceLock,
            "core::cell::lazy::LazyCell" => Self::LazyCell,
            "std::sync::lazy_lock::LazyLock" => Self::LazyLock,
            "std::sync::once::Once" => Self::Once,
            "std::sync::once::OnceState" => Self::OnceState,
            "core::cell::Ref" => Self::Ref,
            "core::cell::RefMut" => Self::RefMut,
            "core::cell::BorrowError" => Self::BorrowError,
            "core::cell::BorrowMutError" => Self::BorrowMutError,
            "core::mem::maybe_uninit::MaybeUninit" => Self::MaybeUninit,
            "core::mem::manually_drop::ManuallyDrop" => Self::ManuallyDrop,
            "core::cell::UnsafeCell" => Self::UnsafeCell,
            "core::mem::transmutability::Assume" => Self::Assume,
            "std::process::ExitCode" => Self::ExitCode,
            "core::fmt::Arguments" => Self::FmtArguments,
            "core::fmt::rt::Argument" => Self::FmtArgument,
            "core::num::error::ParseIntError" => Self::ParseIntError,
            "core::str::error::Utf8Error" => Self::Utf8Error,
            "alloc::string::FromUtf8Error" => Self::FromUtf8Error,
            "core::num::error::TryFromIntError" => Self::TryFromIntError,
            "core::char::TryFromCharError"
            | "core::char::convert::TryFromCharError"
            | "std::char::TryFromCharError" => Self::TryFromCharError,
            "core::num::nonzero::NonZero" => Self::NonZero,
            "core::char::convert::CharTryFromError" => Self::CharTryFromError,
            "core::array::TryFromSliceError" => Self::TryFromSliceError,
            "core::time::Duration" => Self::Duration,
            "core::num::float_parse::ParseFloatError" => Self::ParseFloatError,
            "core::str::error::ParseBoolError" => Self::ParseBoolError,
            "core::char::convert::ParseCharError" => Self::ParseCharError,
            "core::char::decode::DecodeUtf16Error" => Self::DecodeUtf16Error,
            "core::str::lossy::Utf8Chunk" => Self::Utf8Chunk,
            "core::num::FpCategory" => Self::FpCategory,
            "core::num::error::IntErrorKind" => Self::IntErrorKind,
            "core::cmp::Ordering" => Self::Ordering,
            "core::fmt::Alignment" | "core::fmt::rt::Alignment" => Self::Alignment,
            "core::panicking::AssertKind" => Self::AssertKind,
            "core::str::iter::Chars" => Self::Chars,
            "core::char::ToLowercase" => Self::CharToLowercase,
            "core::char::ToUppercase" => Self::CharToUppercase,
            "core::ops::range::RangeFull" => Self::RangeFull,
            "core::marker::PhantomData" => Self::PhantomData,
            "core::future::ResumeTy" | "core::task::wake::Context" => Self::Context,
            "core::task::wake::Waker" => Self::Waker,
            "core::task::wake::LocalWaker" => Self::LocalWaker,
            "core::task::wake::ContextBuilder" => Self::ContextBuilder,
            "core::task::wake::RawWaker" => Self::RawWaker,
            "core::task::wake::RawWakerVTable" => Self::RawWakerVTable,
            "core::task::poll::Poll" => Self::Poll,
            "core::ops::control_flow::ControlFlow" => Self::ControlFlow,
            "core::ops::range::Bound" => Self::Bound,
            "alloc::borrow::Cow" => Self::Cow,
            "core::pin::Pin" => Self::Pin,
            "alloc::vec::splice::Splice" => Self::VecSplice,
            "core::slice::iter::Windows" => Self::Windows,
            "core::slice::iter::Chunks" => Self::Chunks,
            "core::str::iter::CharIndices" => Self::CharIndices,
            "core::str::iter::Bytes" => Self::Bytes,
            "core::str::iter::Split" => Self::StrSplit,
            "core::str::iter::SplitWhitespace" => Self::SplitWhitespace,
            "core::str::iter::Lines" => Self::Lines,
            "core::fmt::Error" => Self::FmtError,
            "core::fmt::Formatter" => Self::Formatter,
            "core::alloc::layout::Layout" => Self::Layout,
            "core::alloc::layout::LayoutError" => Self::LayoutError,
            "core::fmt::builders::DebugStruct" => Self::DebugStruct,
            "core::fmt::builders::DebugTuple" => Self::DebugTuple,
            "core::fmt::builders::DebugList" => Self::DebugList,
            "core::fmt::builders::DebugSet" => Self::DebugSet,
            "core::fmt::builders::DebugMap" => Self::DebugMap,
            "std::collections::HashMap" | "std::collections::hash::map::HashMap" => Self::HashMap,
            "std::collections::HashSet" | "std::collections::hash::set::HashSet" => Self::HashSet,
            "std::collections::BTreeMap" | "alloc::collections::btree::map::BTreeMap" => {
                Self::BTreeMap
            }
            "std::collections::BTreeSet" | "alloc::collections::btree::set::BTreeSet" => {
                Self::BTreeSet
            }
            "std::collections::VecDeque" | "alloc::collections::vec_deque::VecDeque" => {
                Self::VecDeque
            }
            "std::collections::LinkedList" | "alloc::collections::linked_list::LinkedList" => {
                Self::LinkedList
            }
            "std::collections::BinaryHeap" | "alloc::collections::binary_heap::BinaryHeap" => {
                Self::BinaryHeap
            }
            "alloc::collections::binary_heap::PeekMut" => Self::PeekMut,
            "core::cmp::Reverse" => Self::Reverse,
            "core::num::wrapping::Wrapping" => Self::Wrapping,
            "core::num::saturating::Saturating" => Self::Saturating,
            "core::panic::unwind_safe::AssertUnwindSafe" => Self::AssertUnwindSafe,
            "std::collections::hash::map::IntoIter"
            | "alloc::collections::btree::map::IntoIter" => Self::HashMapIntoIter,
            "std::collections::hash::map::Iter" | "alloc::collections::btree::map::Iter" => {
                Self::HashMapIter
            }
            "std::collections::hash::map::Values" | "alloc::collections::btree::map::Values" => {
                Self::MapValues
            }
            "std::collections::hash::map::Keys" | "alloc::collections::btree::map::Keys" => {
                Self::MapKeys
            }
            "std::collections::hash::map::IntoValues"
            | "alloc::collections::btree::map::IntoValues" => Self::MapIntoValues,
            "std::collections::hash::map::IntoKeys"
            | "alloc::collections::btree::map::IntoKeys" => Self::MapIntoKeys,
            "alloc::collections::btree::map::Range" => Self::BTreeMapRange,
            "std::collections::hash::map::Entry" => Self::HashEntry(EntryVariant::Entry),
            "std::collections::hash::map::OccupiedEntry" => Self::HashEntry(EntryVariant::Occupied),
            "std::collections::hash::map::VacantEntry" => Self::HashEntry(EntryVariant::Vacant),
            "alloc::collections::btree::map::entry::Entry" => Self::BTreeEntry(EntryVariant::Entry),
            "alloc::collections::btree::map::entry::OccupiedEntry" => {
                Self::BTreeEntry(EntryVariant::Occupied)
            }
            "alloc::collections::btree::map::entry::VacantEntry" => {
                Self::BTreeEntry(EntryVariant::Vacant)
            }
            "core::ops::range::RangeTo" => Self::RangeTo,
            "core::ops::range::RangeToInclusive" => Self::RangeToInclusive,
            "core::iter::adapters::peekable::Peekable" => Self::Peekable,
            _ => {
                return PathType::parse(path)
                    .map(Self::Path)
                    .or_else(|| CStrType::parse(path).map(Self::CStr))
                    .or_else(|| EnvType::parse(path).map(Self::Env))
                    .or_else(|| FsType::parse(path).map(Self::Fs))
                    .or_else(|| ProcessType::parse(path).map(Self::Process))
                    .or_else(|| ProcMacroType::parse(path).map(Self::ProcMacro));
            }
        })
    }
}
