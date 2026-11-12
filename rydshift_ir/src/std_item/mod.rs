//! Items of the standard library, as enums. `resolve` parses a definition path into one of
//! these once; nothing after it sees the path.

/// An enum of standard items, each parsed from the names Rust gives it.
macro_rules! parsed_items {
    ($(#[$attribute:meta])* $visibility:vis enum $name:ident { $($(#[$variant_attribute:meta])* $variant:ident = $rust:literal $(| $alias:literal)*,)* }) => {
        $(#[$attribute])*
        #[derive(serde::Serialize, serde::Deserialize, Clone, Copy, PartialEq, Eq, Hash, Debug)]
        $visibility enum $name {
            $($(#[$variant_attribute])* $variant,)*
        }

        impl $name {
            pub fn parse(name: &str) -> Option<Self> {
                Some(match name {
                    $($rust $(| $alias)* => Self::$variant,)*
                    _ => return None,
                })
            }
        }
    };
}

/// An enum of methods that keeps the name Rust gives each: parsed into a variant once and
/// printed from it, with no string compared in between.
macro_rules! named_methods {
    ($(#[$attribute:meta])* $visibility:vis enum $name:ident { $($(#[$variant_attribute:meta])* $variant:ident = $rust:literal,)* }) => {
        parsed_items! {
            $(#[$attribute])*
            $visibility enum $name {
                $($(#[$variant_attribute])* $variant = $rust,)*
            }
        }

        impl $name {
            /// The method's name in Rust.
            pub const fn name(self) -> &'static str {
                match self {
                    $(Self::$variant => $rust,)*
                }
            }
        }
    };
}

pub mod any;
pub mod atomic;
pub mod cell;
pub mod char;
pub mod clone;
pub mod cmp;
pub mod collection;
pub mod collection_method;
pub mod constant;
pub mod duration;
pub mod fmt;
pub mod future;
pub mod hasher;
pub mod hint;
pub mod io;
pub mod io_buffered;
pub mod iter;
pub mod iterator_type;
pub mod layout;
pub mod library;
pub mod mem;
pub mod non_zero;
pub mod num;
pub mod ops;
pub mod option_result;
pub mod ownership;
pub mod panic;
pub mod range;
mod saturating;
pub mod slice;
pub mod slice_runs;
pub mod special;
pub mod string;
pub mod sync;
pub mod thread;
pub mod traits;
mod type_paths;
pub mod unwind;
pub mod vec;

use super::operator::{BinaryOp, UnaryOp};
use any::AnyFunction;
use atomic::AtomicFunction;
use cell::CellFunction;
use char::CharFunction;
use clone::CloneFunction;
use cmp::CmpFunction;
use collection::CollectionFunction;
use collection_method::CollectionCall;
use duration::DurationFunction;
use fmt::{FmtFunction, FmtTrait};
use future::FutureFunction;
use hint::HintFunction;
use io::IoFunction;
use iter::IterFunction;
use layout::LayoutFunction;
use library::LibraryFunction;
use mem::MemFunction;
use net::NetFunction;
use num::NumFunction;
use ops::OpsFunction;
use option_result::OptionResultFunction;
use panic::PanicFunction;
use range::RangeFunction;
use slice::SliceFunction;
use slice_runs::SliceRunsFunction;
use string::StringFunction;
use sync::SyncFunction;
use thread::ThreadFunction;
use traits::ViewTrait;
use unwind::UnwindFunction;
use vec::VecFunction;

/// Which of a map's entry types a value is of: `Entry`, or the entry one of its variants holds.
/// The three are one value in the runtime, which an entry's pattern binds as it is.
#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, PartialEq, Eq, Hash, Debug)]
#[cfg_attr(not(feature = "exhaustive"), non_exhaustive)]
pub enum EntryVariant {
    Entry,
    Occupied,
    Vacant,
}

/// A type of the standard library.
#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, PartialEq, Eq, Hash, Debug)]
#[cfg_attr(not(feature = "exhaustive"), non_exhaustive)]
pub enum StdType {
    Option,
    Result,
    String,
    Vec,
    SliceIter,
    SliceIterMut,
    OptionIter,
    RangeInclusive,
    Range,
    RangeFrom,
    Box,
    /// `Rc` and `Arc`: the same pointer, whose counts a runtime with threads changes atomically.
    Rc,
    /// `rc::Weak` and `sync::Weak`, a pointer that does not keep its value alive.
    Weak,
    Mutex,
    MutexGuard,
    RwLock,
    RwLockReadGuard,
    RwLockWriteGuard,
    PoisonError,
    TryLockError,
    Instant,
    SystemTime,
    SystemTimeError,
    /// `std::hash::DefaultHasher`, SipHash-1-3 with the keys `DefaultHasher::new` gives it.
    DefaultHasher,
    /// `std::hash::RandomState`, the state of hashers whose hashes no program can rely on.
    RandomState,
    /// `core::hash::BuildHasherDefault<H>`, which makes each hasher with `H::default()`.
    BuildHasherDefault,
    Cell,
    RefCell,
    /// The cells written once, and the lazy cells, each a `Cell` or a `Lock`.
    OnceCell,
    OnceLock,
    LazyCell,
    LazyLock,
    /// `core::cell::Ref`, the guard of a shared borrow of a `RefCell`.
    Ref,
    /// `core::cell::RefMut`, the guard of a mutable borrow of a `RefCell`.
    RefMut,
    /// What `RefCell::try_borrow` gives while the cell is borrowed mutably.
    BorrowError,
    /// What `RefCell::try_borrow_mut` gives while the cell is borrowed.
    BorrowMutError,
    MaybeUninit,
    /// `mem::ManuallyDrop`: the value it holds, whose drop glue never runs.
    ManuallyDrop,
    /// `cell::UnsafeCell`: the value it holds, which only a raw pointer, and so an island,
    /// changes through a shared reference.
    UnsafeCell,
    /// `mem::Assume`, the four guarantees of a transmutation query.
    Assume,
    /// `process::ExitCode`, the status a `main` ends the process with.
    ExitCode,
    /// `core::fmt::Arguments`, the value `format_args!` builds.
    FmtArguments,
    /// `core::fmt::rt::Argument`, one formatted argument.
    FmtArgument,
    ParseIntError,
    /// `str::Utf8Error`: where bytes stop being UTF-8.
    Utf8Error,
    /// `string::FromUtf8Error`: the bytes that are not UTF-8, and where they stop being.
    FromUtf8Error,
    TryFromIntError,
    /// `char::TryFromCharError`: a `char` outside an integer type's range.
    TryFromCharError,
    /// `char::CharTryFromError`: a `u32` that is no `char`.
    CharTryFromError,
    Duration,
    ParseFloatError,
    ParseBoolError,
    ParseCharError,
    /// `num::FpCategory`, held by its variant's name.
    FpCategory,
    Ordering,
    /// `fmt::Alignment`.
    Alignment,
    AssertKind,
    Chars,
    CharToLowercase,
    CharToUppercase,
    RangeFull,
    PhantomData,
    Future,
    Context,
    Waker,
    Poll,
    /// `core::ops::ControlFlow<B, C>`, the result of branching a `Try` value.
    ControlFlow,
    /// `core::ops::Bound`, one end of a range.
    Bound,
    /// `alloc::borrow::Cow`: its arguments are the type it borrows and the type that owns one.
    Cow,
    /// The runtime's range a value the standard library takes as `impl RangeBounds<T>` is made:
    /// a type of the IR's alone, whose argument is `T`.
    RangeView,
    Pin,
    VecSplice,
    Windows,
    Chunks,
    CharIndices,
    Bytes,
    StrSplit,
    SplitWhitespace,
    Lines,
    FmtError,
    Formatter,
    /// `alloc::Layout`, held as its size and alignment.
    Layout,
    /// The builders a `Formatter` gives for writing a value's `Debug` by its parts.
    DebugStruct,
    DebugTuple,
    DebugList,
    DebugSet,
    DebugMap,
    HashMap,
    HashSet,
    BTreeMap,
    BTreeSet,
    VecDeque,
    BinaryHeap,
    /// `binary_heap::PeekMut<T>`, the guard of a mutable borrow of a heap's greatest element,
    /// which sifts it down as it drops where it was lent mutably.
    PeekMut,
    Reverse,
    /// `panic::AssertUnwindSafe<T>`, the value it marks as safe across an unwind boundary.
    AssertUnwindSafe,
    HashMapIntoIter,
    HashMapIter,
    MapValues,
    MapKeys,
    /// A map's `IntoValues`, which owns the map: each item drops the key beside it.
    MapIntoValues,
    /// A map's `IntoKeys`, which owns the map: each item drops the value beside it.
    MapIntoKeys,
    BTreeMapRange,
    HashEntry(EntryVariant),
    BTreeEntry(EntryVariant),
    RangeTo,
    RangeToInclusive,
    Peekable,
    /// `TypeId`: the identity of a type, as the text that names it.
    TypeId,
    /// `mem::Discriminant` of an enum: its variant's discriminant, as the integer the enum's
    /// discriminants are.
    Discriminant,
    /// `num::NonZero` of an integer, its argument: a value of the integer that is not zero, held
    /// as the integer, which its impls write, compare and hash as the integer.
    NonZero,
    /// `num::Wrapping` of an integer, its argument: its arithmetic wraps, and it writes,
    /// compares and hashes as the integer.
    Wrapping,
    /// `num::Saturating` of an integer, its argument: its arithmetic saturates, and it writes,
    /// compares and hashes as the integer.
    Saturating,
    /// An iterator of the standard library that has no type of its own here. Its first
    /// argument is the type of its items, then the types `StdIterator::named_types` names,
    /// then the types of the values it owns, which are dropped with it.
    Iterated(iterator_type::StdIterator),
    /// `thread::JoinHandle` and `thread::ScopedJoinHandle`: what a thread gives, or the payload
    /// of its panic, once it ends.
    JoinHandle,
    ScopedJoinHandle,
    /// `thread::Scope`, whose threads its `scope` joins.
    ThreadScope,
    ThreadBuilder,
    /// `thread::Thread`, a handle of a thread: its name and its id.
    Thread,
    ThreadId,
    /// `thread::LocalKey`, a `thread_local!`: each thread's own value of its type argument.
    LocalKey,
    /// `thread::AccessError`, what `try_with` gives of a key its thread has destroyed.
    AccessError,
    Condvar,
    WaitTimeoutResult,
    Barrier,
    BarrierWaitResult,
    Sender,
    SyncSender,
    Receiver,
    SendError,
    TrySendError,
    RecvError,
    TryRecvError,
    RecvTimeoutError,
    /// `sync::atomic::Atomic<T>`, of a `bool` or an integer.
    Atomic,
    /// `sync::atomic::Ordering`, how an atomic access is ordered among the others.
    AtomicOrdering,
    /// `io::Error`: an operating system's error code, or a kind and a message of the library's.
    IoError,
    /// `io::ErrorKind`, held by its variant's name.
    IoErrorKind,
    /// `io::Cursor`: what it holds, read and written from a place it keeps.
    Cursor,
    /// `io::SeekFrom`: where a seek counts from, and how far.
    SeekFrom,
    /// `io::Empty`, `io::Repeat` and `io::Sink`.
    IoEmpty,
    IoRepeat,
    IoSink,
    /// `io::Take` and `io::Chain`: a reader read up to a limit, and two readers one after the
    /// other.
    IoTake,
    IoChain,
    /// `io::Stdout`, a handle of standard output.
    Stdout,
    /// `io::StdoutLock`, standard output's reentrant lock, released as it is dropped.
    StdoutLock,
    /// `io::Stderr`, a handle of standard error.
    Stderr,
    /// `io::StderrLock`, standard error's reentrant lock, released as it is dropped.
    StderrLock,
    /// `net::IpAddr`, either a version-four or version-six address.
    IpAddr,
    /// `net::Ipv4Addr`, held as its 32 network-order bits.
    Ipv4Addr,
    /// `net::Ipv6Addr`, held as its 128 network-order bits.
    Ipv6Addr,
    /// `net::SocketAddr`, either a version-four or version-six socket address, whose arguments
    /// are the two.
    SocketAddr,
    /// `net::SocketAddrV4`, an address and a port.
    SocketAddrV4,
    /// `net::SocketAddrV6`, an address, a port, a flow and a scope.
    SocketAddrV6,
    /// `net::AddrParseError`, which kind of address text failed to parse as.
    AddrParseError,
    /// `collections::TryReserveError`, what a `try_reserve` reports where the room it asks for
    /// cannot be laid out.
    TryReserveError,
    /// `io::BufReader`, `io::BufWriter` and `io::LineWriter`, each of the reader or writer it
    /// wraps, and `io::IntoInnerError` of the writer a failed flush gives back.
    BufReader,
    BufWriter,
    LineWriter,
    IntoInnerError,
    /// `io::WriterPanicked`, the bytes a writer whose inner writer panicked still buffered.
    WriterPanicked,
    /// `panic::PanicHookInfo`, what the hook is told of a panic.
    PanicHookInfo,
    /// `panic::Location`, where in the source a panic is.
    PanicLocation,
    /// Any other iterator of the standard library, which cannot be cloned: a draining or a
    /// mutably borrowing one. Its first argument is the type of its items; the rest are the
    /// types of the values it owns.
    Iterator,
}

/// A trait of the standard library.
#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, PartialEq, Eq, Hash, Debug)]
#[cfg_attr(not(feature = "exhaustive"), non_exhaustive)]
pub enum StdTrait {
    Fmt(FmtTrait),
    Clone,
    Copy,
    PartialEq,
    Eq,
    PartialOrd,
    Ord,
    Hash,
    Hasher,
    /// `fmt::Write`: formatted text written into a program's value.
    FmtWrite,
    /// `io::Write`: bytes written to a sink that may take fewer than it is handed, or fail.
    IoWrite,
    /// `io::Read`, `io::BufRead` and `io::Seek`.
    IoRead,
    BufRead,
    Seek,
    /// `BuildHasher`: what a hash map makes its hashers with.
    BuildHasher,
    Default,
    StructuralPartialEq,
    TrivialClone,
    Iterator,
    /// `Freeze`: values that have no interior mutability behind a shared reference.
    Freeze,
    /// `Tuple`: the compiler-known set of tuple types.
    Tuple,
    /// `FusedIterator`: once it returns `None`, every later `next` returns `None` too.
    FusedIterator,
    /// `TrustedLen`: an iterator whose exact size hint is trusted by the standard library.
    TrustedLen,
    Sized,
    MetaSized,
    /// The trait that overloads a binary operator: `Add`, `BitAnd`.
    Binary(BinaryOp),
    /// The trait of a compound assignment: `AddAssign`.
    Assign(BinaryOp),
    /// `Neg` or `Not`.
    Unary(UnaryOp),
    Deref,
    DerefMut,
    Index,
    IndexMut,
    From,
    FromStr,
    TryFrom,
    Into,
    TryInto,
    IntoIterator,
    FromIterator,
    Drop,
    Future,
    Try,
    FromResidual,
    Fn,
    FnMut,
    FnOnce,
    Error,
    Destruct,
    Send,
    Sync,
    UnwindSafe,
    RefUnwindSafe,
    Unpin,
    Any,
    /// `ConstParamTy_`: what a type of const parameters is.
    ConstParamTy,
    /// `DerefPure`: a `Deref` a deref pattern may call, which says nothing at run time.
    DerefPure,
    /// A trait that borrows one type as another: `AsRef`, `Borrow` and their mutable kin.
    View(ViewTrait),
    ToString,
    ToOwned,
    DoubleEndedIterator,
    ExactSizeIterator,
    Sum,
    Product,
    Extend,
    /// `RangeBounds`: the two ends of a range, which a range or a pair of bounds gives.
    RangeBounds,
    /// `AtomicPrimitive`: what an atomic holds. Generic code calls no method of it and only holds
    /// an atomic of its type parameter.
    AtomicPrimitive,
}

/// A function, method or constructor of the standard library.
#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, PartialEq, Eq, Hash, Debug)]
#[cfg_attr(not(feature = "exhaustive"), non_exhaustive)]
pub enum StdItem {
    Any(AnyFunction),
    Cell(CellFunction),
    Char(CharFunction),
    Clone(CloneFunction),
    Collection(CollectionFunction),
    Cmp(CmpFunction),
    Duration(DurationFunction),
    Fmt(FmtFunction),
    Future(FutureFunction),
    Hint(HintFunction),
    Iter(IterFunction),
    Io(IoFunction),
    Layout(LayoutFunction),
    Mem(MemFunction),
    Net(NetFunction),
    Num(NumFunction),
    OptionResult(OptionResultFunction),
    Ops(OpsFunction),
    Panic(PanicFunction),
    Range(RangeFunction),
    Slice(SliceFunction),
    SliceRuns(SliceRunsFunction),
    String(StringFunction),
    Vec(VecFunction),
    Library(LibraryFunction),
    CollectionMethod(CollectionCall),
    Thread(ThreadFunction),
    Sync(SyncFunction),
    Atomic(AtomicFunction),
    Unwind(UnwindFunction),
}

impl StdItem {
    /// The item a definition path names.
    pub fn parse(path: &str) -> Option<Self> {
        AnyFunction::parse(path)
            .map(Self::Any)
            .or_else(|| CellFunction::parse(path).map(Self::Cell))
            .or_else(|| CharFunction::parse(path).map(Self::Char))
            .or_else(|| {
                FmtFunction::parse(path)
                    .map(Self::Fmt)
                    .or_else(|| CloneFunction::parse(path).map(Self::Clone))
                    .or_else(|| CollectionFunction::parse(path).map(Self::Collection))
                    .or_else(|| CmpFunction::parse(path).map(Self::Cmp))
                    .or_else(|| DurationFunction::parse(path).map(Self::Duration))
                    .or_else(|| FutureFunction::parse(path).map(Self::Future))
                    .or_else(|| HintFunction::parse(path).map(Self::Hint))
                    .or_else(|| StringFunction::parse(path).map(Self::String))
                    .or_else(|| VecFunction::parse(path).map(Self::Vec))
                    .or_else(|| IterFunction::parse(path).map(Self::Iter))
                    .or_else(|| IoFunction::parse(path).map(Self::Io))
                    .or_else(|| LayoutFunction::parse(path).map(Self::Layout))
                    .or_else(|| MemFunction::parse(path).map(Self::Mem))
                    .or_else(|| NumFunction::parse(path).map(Self::Num))
                    .or_else(|| OptionResultFunction::parse(path).map(Self::OptionResult))
                    .or_else(|| OpsFunction::parse(path).map(Self::Ops))
                    .or_else(|| PanicFunction::parse(path).map(Self::Panic))
                    .or_else(|| RangeFunction::parse(path).map(Self::Range))
                    .or_else(|| SliceFunction::parse(path).map(Self::Slice))
                    .or_else(|| LibraryFunction::parse(path).map(Self::Library))
                    .or_else(|| CollectionCall::parse(path).map(Self::CollectionMethod))
                    .or_else(|| ThreadFunction::parse(path).map(Self::Thread))
                    .or_else(|| SyncFunction::parse(path).map(Self::Sync))
                    .or_else(|| AtomicFunction::parse(path).map(Self::Atomic))
                    .or_else(|| UnwindFunction::parse(path).map(Self::Unwind))
            })
    }
}
