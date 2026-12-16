//! What a value of each type of the standard library holds that its drop reaches.

use rydshift_ir::std_item::fs::FsType;
use rydshift_ir::std_item::{EntryVariant, StdType};

/// How the glue of a type of the standard library's is made.
#[derive(Clone, Copy)]
pub(super) enum Held {
    /// A vector's elements, each dropped in order.
    Elements,
    /// A deque's elements, front to back, as its two halves are dropped one after the other.
    Ring,
    /// A heap's elements, in the order its vector holds them.
    Heap,
    /// What a tree holds, which it drops with the drops it was made with, each child's subtree
    /// before its node's own pairs, as `drop_tree` does.
    Tree,
    /// The key a vacant entry of a tree holds, which it drops with its map's drops.
    TreeKey,
    /// What a `Reverse`, a `Wrapping`, a `Saturating` or a `SendError` wraps.
    Wrapped,
    /// What the variants named hold.
    Variants(&'static [&'static str]),
    /// A range's ends, these fields of it, each dropped in order.
    Span(&'static [&'static str]),
    /// What a `Ready` holds.
    Ready,
    /// What an owned `Cow` owns; a borrowed one owns nothing.
    Owned,
    /// What `Some` holds.
    Payload,
    /// What `Ok` or `Err` holds.
    Cases,
    /// What a box holds, or the function's `Owning` a box of one is.
    Boxed,
    /// What a pin pins, or an `UnsafeCell` holds: the value itself.
    Pinned,
    /// What a cell or a lock holds.
    Contents,
    /// A hash map's or a hash set's state, then its entries in the order it iterates, the rest
    /// left undropped once one panics, as hashbrown's table drops them.
    Table,
    /// What a lock's error would have given.
    Poisoned,
    /// The `PoisonError` a `try_lock`'s error may hold.
    TryLocked,
    /// An `Rc`'s reference, and what it holds once none is left.
    Counted,
    /// A weak reference, given back.
    Weak,
    /// A guard's borrow or lock, given back.
    Guard,
    /// A heap's guard, which sifts the greatest down where it was lent mutably, by comparisons
    /// that may panic.
    Sifting,
    /// A thread's handle let go of, which drops what the thread gives, or its panic's payload,
    /// where nothing joined it.
    Joined,
    /// A channel's sender or receiver, whose drop disconnects it, and drops what a receiver's
    /// channel still holds.
    Channel,
    /// What a future's body holds across a suspension, which its type names after what it gives.
    Suspended,
    /// What an iterator still holds of what its type says it owns, which the runtime's drops.
    Iterated,
    /// A vector's splice, whose drop puts its replacements in, whatever they are.
    Spliced,
    /// What an iterator the IR names no further still holds: a drain's, a tree's, or one a value
    /// was made by its `IntoIterator`, which holds what that made of the value.
    Made,
    /// The key a vacant entry of a hash map holds; an occupied one dropped its key as it was made.
    VacantKey,
    /// Nothing: neither `MaybeUninit` nor `ManuallyDrop` drops what it holds.
    Kept,
    /// Nothing: it owns no value of its type arguments, as a borrowing iterator, a formatter's
    /// builder, a hasher or an error does.
    Borrowed,
    /// An `io::Error` drops the custom error it owns, where it has one.
    IoError,
    /// A file closes its descriptor, a directory's entry lets go of the stream it holds, and a
    /// waker of the closure it calls.
    Closes,
    /// The pattern a split searches by, a closure that may own values, which its searcher holds.
    Pattern,
    /// A cell written once: its value, where it holds one.
    Once,
    /// A lazy cell: its value, or the closure it has not run, which it drops itself.
    Lazy,
    /// A struct of these fields, each of the next of its type arguments: a cursor, `Take` and
    /// `Chain`.
    Fields(&'static [&'static str]),
    /// A buffered writer, which flushes what it buffers as it drops unless its writer panicked,
    /// then drops the writer it wraps at this path of fields.
    Flushes(&'static [&'static str]),
}

impl Held {
    pub(super) fn of(std_type: StdType) -> Held {
        match std_type {
            // A list's elements, front to back, as its drop pops them.
            StdType::Vec | StdType::LinkedList => Held::Elements,
            StdType::VecDeque => Held::Ring,
            StdType::BinaryHeap => Held::Heap,
            StdType::BTreeMap | StdType::BTreeSet => Held::Tree,
            StdType::BTreeEntry(EntryVariant::Entry | EntryVariant::Vacant) => Held::TreeKey,
            StdType::Reverse
            | StdType::Wrapping
            | StdType::Saturating
            | StdType::AssertUnwindSafe
            | StdType::SendError => Held::Wrapped,
            StdType::Bound => Held::Variants(&["Included", "Excluded"]),
            StdType::TrySendError => Held::Variants(&["Full", "Disconnected"]),
            StdType::Range | StdType::RangeInclusive => Held::Span(&["start", "end"]),
            StdType::RangeFrom => Held::Span(&["start"]),
            StdType::RangeTo | StdType::RangeToInclusive => Held::Span(&["end"]),
            StdType::Poll => Held::Ready,
            StdType::Cow => Held::Owned,
            StdType::Option => Held::Payload,
            StdType::Result | StdType::ControlFlow => Held::Cases,
            StdType::Box => Held::Boxed,
            StdType::Pin | StdType::UnsafeCell => Held::Pinned,
            StdType::Cell | StdType::RefCell | StdType::Mutex | StdType::RwLock => Held::Contents,
            StdType::OnceCell | StdType::OnceLock => Held::Once,
            StdType::LazyCell | StdType::LazyLock => Held::Lazy,
            StdType::Cursor | StdType::IoTake | StdType::BufReader => Held::Fields(&["inner"]),
            StdType::IntoInnerError => Held::Fields(&["writer"]),
            StdType::BufWriter => Held::Flushes(&["inner"]),
            StdType::LineWriter => Held::Flushes(&["inner", "inner"]),
            StdType::IoChain => Held::Fields(&["first", "second"]),
            StdType::PoisonError => Held::Poisoned,
            StdType::HashMap | StdType::HashSet => Held::Table,
            StdType::TryLockError => Held::TryLocked,
            StdType::Rc => Held::Counted,
            StdType::Weak => Held::Weak,
            StdType::Ref
            | StdType::RefMut
            | StdType::MutexGuard
            | StdType::RwLockReadGuard
            | StdType::RwLockWriteGuard
            | StdType::StdoutLock
            | StdType::StderrLock
            | StdType::StdinLock => Held::Guard,
            StdType::PeekMut => Held::Sifting,
            StdType::Fs(FsType::File | FsType::DirEntry) | StdType::Waker | StdType::LocalWaker => {
                Held::Closes
            }
            StdType::Process(held) if held.drop_name().is_some() => Held::Closes,
            StdType::Fs(FsType::TryLockError) => Held::IoError,
            StdType::Future => Held::Suspended,
            StdType::JoinHandle | StdType::ScopedJoinHandle => Held::Joined,
            StdType::Sender | StdType::SyncSender | StdType::Receiver => Held::Channel,
            StdType::Iterated(_)
            | StdType::Peekable
            | StdType::HashMapIntoIter
            | StdType::MapIntoKeys
            | StdType::MapIntoValues => Held::Iterated,
            StdType::Iterator => Held::Made,
            StdType::StrSplit => Held::Pattern,
            StdType::VecSplice => Held::Spliced,
            StdType::HashEntry(EntryVariant::Entry | EntryVariant::Vacant) => Held::VacantKey,
            StdType::MaybeUninit | StdType::ManuallyDrop => Held::Kept,
            StdType::HashEntry(EntryVariant::Occupied)
            | StdType::BTreeEntry(EntryVariant::Occupied)
            | StdType::String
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
            | StdType::Fs(
                FsType::OpenOptions
                | FsType::Metadata
                | FsType::FileType
                | FsType::Permissions
                | FsType::DirBuilder
                | FsType::FileTimes,
            )
            | StdType::WriterPanicked
            | StdType::IoSlice
            | StdType::IoSliceMut
            | StdType::BorrowedBuf
            | StdType::BorrowedCursor
            | StdType::Stdout
            | StdType::Stderr
            | StdType::Stdin
            | StdType::SliceIter
            | StdType::SliceIterMut
            | StdType::OptionIter
            | StdType::Instant
            | StdType::SystemTime
            | StdType::SystemTimeError
            | StdType::DefaultHasher
            | StdType::RandomState
            | StdType::BuildHasherDefault
            | StdType::Assume
            | StdType::ExitCode
            | StdType::Process(_)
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
            | StdType::ProcMacro(_)
            | StdType::Once
            | StdType::OnceState
            | StdType::Ordering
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
            | StdType::TypeId
            | StdType::Discriminant
            | StdType::NonZero
            | StdType::ThreadScope
            | StdType::ThreadBuilder
            | StdType::Thread
            | StdType::ThreadId
            | StdType::LocalKey
            | StdType::Condvar
            | StdType::WaitTimeoutResult
            | StdType::Barrier
            | StdType::BarrierWaitResult
            | StdType::RecvError
            | StdType::TryRecvError
            | StdType::RecvTimeoutError
            | StdType::Atomic
            | StdType::AtomicOrdering
            | StdType::Ipv6MulticastScope
            | StdType::IoErrorKind
            | StdType::AccessError
            | StdType::PanicHookInfo
            | StdType::PanicLocation
            | StdType::SeekFrom
            | StdType::IoEmpty
            | StdType::IoRepeat
            | StdType::IoSink => Held::Borrowed,
            StdType::IoError => Held::IoError,
        }
    }
}
