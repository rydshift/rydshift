//! How each standard type is dropped.

use rydshift_ir::std_item::StdType;
use rydshift_ir::std_item::fs::FsType;

/// What dropping a value of a standard type does.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum StdDrop {
    /// Nothing that shows: it owns no value of its type arguments, or never drops one.
    Nothing,
    /// It gives something back and holds nothing to drop: a borrow guard, a weak pointer.
    Releases,
    /// An `io::Error`, which drops the error it was made of, where it was made of one: a trait
    /// object, whose glue is its vtable's.
    Erased,
    /// A shared pointer: its count goes down, and the last one drops the value inside.
    Shared,
    /// A box or a pin, which is the value it holds.
    Boxed,
    /// A `Reverse`, whose one field is the value it holds.
    Field,
    /// A range, whose ends are values it holds: its start, then its end, those it has.
    Ends,
    /// An option: its payload, when it has one.
    Payload,
    /// A result: its value or its error.
    OkOrError,
    /// A tagged enum (`Poll`, `Bound`): its value, in a variant that holds one.
    Tagged,
    /// A collection that is iterated element by element.
    Elements,
    /// A map, iterated entry by entry: a key and a value.
    Entries,
    /// A hash map or set: the state that makes its hashers, then its entries in the order it
    /// iterates, the rest left undropped once one panics, as hashbrown's table drops them.
    Table,
    /// A cell, whose value is taken out to be dropped.
    Cell,
    /// A `RefCell`, whose value is taken out to be dropped.
    RefCell,
    /// A cell written once: its value, where it holds one.
    Once,
    /// An object of the runtime's whose members are each the value of the type argument at the
    /// same position: a cursor's `inner`, a `Take`'s, a `Chain`'s two readers.
    Members(&'static [&'static str]),
    /// A buffered writer, which flushes what it buffers as it drops unless its writer panicked,
    /// then drops the writer it wraps at this path of members.
    Flushes(&'static [&'static str]),
    /// A lazy cell: its value, or the closure it has not run.
    Lazy,
    /// An iterator, which drops the items it still holds, or a future, which drops what it
    /// captured and what it kept across its last suspension. Its arguments after the first are
    /// the types of the values it owns.
    Iterator,
    /// A `Splice`, whose drop puts the replacement in.
    Splices,
    /// A lock, whose value is read out to be dropped.
    Lock,
    /// A `PoisonError`, which holds the guard its lock was taken with.
    Poisoned,
    /// A `TryLockError`, which holds a `PoisonError` where its lock is poisoned.
    TryLocked,
    /// A map's entry, which holds the key it was made with while it is vacant.
    VacantKey,
    /// A file, a child's pipes, or what a command holds of either, whose descriptors the runtime
    /// closes as it drops.
    Closes,
    /// A waker, which lets go of the closure it calls.
    Wakes,
}

pub(super) fn std_drop(std_type: StdType) -> StdDrop {
    match std_type {
        StdType::Ref
        | StdType::RefMut
        | StdType::Weak
        | StdType::MutexGuard
        | StdType::RwLockReadGuard
        | StdType::RwLockWriteGuard
        | StdType::PeekMut => StdDrop::Releases,
        StdType::Rc => StdDrop::Shared,
        StdType::Box | StdType::Pin | StdType::UnsafeCell => StdDrop::Boxed,
        StdType::Reverse | StdType::AssertUnwindSafe => StdDrop::Field,
        StdType::Poll | StdType::Bound | StdType::Cow => StdDrop::Tagged,
        StdType::Option => StdDrop::Payload,
        StdType::Result | StdType::ControlFlow => StdDrop::OkOrError,
        StdType::Vec
        | StdType::VecDeque
        | StdType::BTreeSet
        | StdType::BinaryHeap
        | StdType::LinkedList => StdDrop::Elements,
        StdType::BTreeMap => StdDrop::Entries,
        StdType::HashMap | StdType::HashSet => StdDrop::Table,
        StdType::Cell => StdDrop::Cell,
        StdType::RefCell => StdDrop::RefCell,
        StdType::OnceCell | StdType::OnceLock => StdDrop::Once,
        StdType::Cursor | StdType::IoTake | StdType::BufReader => StdDrop::Members(&["inner"]),
        StdType::IntoInnerError => StdDrop::Members(&["writer"]),
        StdType::BufWriter => StdDrop::Flushes(&["inner"]),
        StdType::LineWriter => StdDrop::Flushes(&["inner", "inner"]),
        StdType::IoChain => StdDrop::Members(&["first", "second"]),
        StdType::LazyCell | StdType::LazyLock => StdDrop::Lazy,
        StdType::Fs(FsType::File) => StdDrop::Closes,
        StdType::Process(held) if held.drop_name().is_some() => StdDrop::Closes,
        StdType::Waker | StdType::LocalWaker => StdDrop::Wakes,
        StdType::String
        | StdType::SliceIter
        | StdType::SliceIterMut
        | StdType::OptionIter
        | StdType::MaybeUninit
        | StdType::ManuallyDrop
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
        | StdType::IoErrorKind
        | StdType::SeekFrom
        | StdType::IoEmpty
        | StdType::IoRepeat
        | StdType::IoSink
        | StdType::Once
        | StdType::OnceState
        | StdType::TypeId
        | StdType::Discriminant
        | StdType::NonZero
        | StdType::Alignment
        | StdType::AssertKind
        | StdType::Chars
        | StdType::CharToLowercase
        | StdType::CharToUppercase
        | StdType::RangeFull
        | StdType::PhantomData
        | StdType::RawWaker
        | StdType::RawWakerVTable
        | StdType::Context
        | StdType::ContextBuilder
        | StdType::RangeView
        | StdType::Windows
        | StdType::Chunks
        | StdType::CharIndices
        | StdType::Bytes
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
        | StdType::HashMapIter
        | StdType::MapValues
        | StdType::MapKeys
        | StdType::BTreeMapRange
        | StdType::Instant
        | StdType::SystemTime
        | StdType::SystemTimeError
        | StdType::DefaultHasher
        | StdType::RandomState
        | StdType::BuildHasherDefault
        | StdType::LocalKey
        | StdType::Wrapping
        | StdType::Saturating
        | StdType::BorrowError
        | StdType::BorrowMutError => StdDrop::Nothing,
        // No value of these is generated: the back end rejects each where it is made.
        StdType::JoinHandle
        | StdType::ScopedJoinHandle
        | StdType::ThreadScope
        | StdType::ThreadBuilder
        | StdType::Thread
        | StdType::ThreadId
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
        | StdType::TryRecvError
        | StdType::RecvTimeoutError
        | StdType::Atomic
        | StdType::AtomicOrdering
        | StdType::Ipv6MulticastScope
        | StdType::Path(_)
        | StdType::CStr(_)
        | StdType::Env(_)
        | StdType::Fs(
            FsType::OpenOptions
            | FsType::Metadata
            | FsType::FileType
            | FsType::Permissions
            | FsType::DirEntry
            | FsType::DirBuilder
            | FsType::FileTimes
            | FsType::TryLockError,
        )
        // An output holds a status and bytes.
        | StdType::Process(_)
        // An empty stream, a variant, or what no value of exists.
        | StdType::ProcMacro(_)
        | StdType::WriterPanicked
        | StdType::IoSlice
        | StdType::IoSliceMut
        | StdType::BorrowedBuf
        | StdType::BorrowedCursor
        | StdType::AccessError
        | StdType::PanicHookInfo
        | StdType::PanicLocation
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
        | StdType::StderrLock => StdDrop::Nothing,
        StdType::PoisonError => StdDrop::Poisoned,
        StdType::IoError => StdDrop::Erased,
        StdType::TryLockError => StdDrop::TryLocked,
        StdType::RangeInclusive
        | StdType::Range
        | StdType::RangeFrom
        | StdType::RangeTo
        | StdType::RangeToInclusive => StdDrop::Ends,
        StdType::HashEntry(_) | StdType::BTreeEntry(_) => StdDrop::VacantKey,
        StdType::Iterator
        | StdType::Iterated(_)
        | StdType::Peekable
        | StdType::Future
        | StdType::HashMapIntoIter
        | StdType::MapIntoKeys
        | StdType::MapIntoValues
        | StdType::StrSplit => StdDrop::Iterator,
        StdType::VecSplice => StdDrop::Splices,
        StdType::Mutex | StdType::RwLock => StdDrop::Lock,
    }
}
