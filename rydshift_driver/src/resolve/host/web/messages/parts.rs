//! What a value of each standard type is made of, as a message: nothing beyond its own bytes,
//! the values of its type arguments, or what does not cross.

use rydshift_ir::std_item::StdType;
use rydshift_ir::std_item::fs::FsType;
use rydshift_ir::std_item::iterator_type::{Drainer, Lender, Owner, StdIterator};
use rydshift_ir::std_item::process::ProcessType;

/// What of a standard type a message is made of: nothing beyond its own bytes, the values of
/// its type arguments, or what does not cross.
pub(super) enum Parts {
    Own,
    Held(Held),
    Place,
    /// A type of the IR's own, which no definition path names.
    Unnamed,
}

/// Which type arguments of a standard type are values it holds.
pub(super) enum Held {
    All,
    /// The first ones: what a collection allocates with is no part of a copy.
    First(usize),
    /// The iterator it adapts and the closure it calls, beside the iterator it made of the last
    /// item it took, whose front and back it holds: a flattening adapter's.
    Flattening,
}

/// What a value of the standard type `standard` is made of, as a message.
pub(super) fn parts(standard: StdType) -> Parts {
    match standard {
        // A `PhantomData` holds nothing, whatever it names, and the others their own bytes.
        StdType::String
        // The bytes of operating-system text and of a path, and what a path is made of, and an
        // error of the environment: what is not UTF-8 of a variable, or nothing.
        | StdType::Path(_)
        // The bytes of a C string, and the errors of making one, which hold bytes and positions.
        | StdType::CStr(_)
        | StdType::Env(_)
        // What of the file system holds values alone, beside a descriptor and a stream of this
        // side's, and an error that holds an `io::Error`.
        | StdType::Fs(
            FsType::OpenOptions
            | FsType::Metadata
            | FsType::FileType
            | FsType::Permissions
            | FsType::DirEntry
            | FsType::DirBuilder
            | FsType::FileTimes,
        )
        | StdType::FmtError
        | StdType::Duration
        | StdType::Ordering
        | StdType::RangeFull
        | StdType::RandomState
        | StdType::BuildHasherDefault
        | StdType::PhantomData
        | StdType::Instant
        | StdType::SystemTime
        | StdType::SystemTimeError
        | StdType::DefaultHasher
        | StdType::BorrowError
        | StdType::BorrowMutError
        | StdType::AccessError
        | StdType::TryFromCharError
        | StdType::CharTryFromError
        | StdType::TryFromSliceError
        | StdType::ParseBoolError
        | StdType::ParseIntError
        | StdType::TryFromIntError
        | StdType::ParseFloatError
        | StdType::ParseCharError
        | StdType::DecodeUtf16Error
        | StdType::Utf8Chunk
        | StdType::Utf8Error
        | StdType::FromUtf8Error
        | StdType::ExitCode
        | StdType::FpCategory
        | StdType::IntErrorKind
        | StdType::TypeId
        | StdType::AssertKind
        | StdType::Alignment
        | StdType::IoErrorKind
        | StdType::AtomicOrdering
        | StdType::Ipv6MulticastScope
        | StdType::IpAddr
        | StdType::Ipv4Addr
        | StdType::Ipv6Addr
        | StdType::SocketAddr
        | StdType::SocketAddrV4
        | StdType::SocketAddrV6
        | StdType::AddrParseError
        | StdType::TryReserveError
        | StdType::CharToLowercase
        | StdType::CharToUppercase
        | StdType::Assume
        | StdType::Stdout
        | StdType::Stderr
        | StdType::Stdin
        | StdType::PanicLocation
        | StdType::Layout
        | StdType::LayoutError
        | StdType::Discriminant
        | StdType::SeekFrom
        | StdType::IoEmpty
        | StdType::IoRepeat
        | StdType::IoSink
        // A buffer of vectored io lends its bytes, which cross as what it lends.
        | StdType::IoSlice
        // Moved, a lock of threads has no thread waiting on it, and an error of a channel holds
        // no channel.
        | StdType::ThreadBuilder
        | StdType::ThreadId
        | StdType::Condvar
        | StdType::WaitTimeoutResult
        | StdType::Barrier
        | StdType::BarrierWaitResult
        | StdType::RecvError
        | StdType::TryRecvError
        | StdType::RecvTimeoutError
        // What steps through text borrows text alone, which crosses as what it has left.
        | StdType::Chars
        | StdType::CharIndices
        | StdType::Bytes
        | StdType::SplitWhitespace
        | StdType::Lines
        // A thread-local's key names the same static on the other side, and an error of io's
        // custom error is a trait object that may be sent to another thread.
        | StdType::LocalKey
        // An empty iterator holds nothing of what it would yield.
        | StdType::Iterated(StdIterator::Empty)
        | StdType::IoError
        | StdType::WriterPanicked
        | StdType::Fs(FsType::TryLockError)
        // A command holds text and what each stream is, a status its number, and an output
        // those and the bytes the child wrote.
        | StdType::Process(
            ProcessType::Command
            | ProcessType::Stdio
            | ProcessType::ExitStatus
            | ProcessType::Output,
        )
        // What of `proc_macro` holds a variant, or is the empty stream, or of which no value
        // exists.
        | StdType::ProcMacro(_)
        // Whether a `Once` has run its closure, or whether it panicked.
        | StdType::Once
        | StdType::OnceState => Parts::Own,
        // What lends a collection's elements holds those it has left, which a copy lends.
        StdType::Iterated(
            StdIterator::BTreeSetRange
            | StdIterator::Borrowing(
                Lender::Result
                | Lender::VecDeque
                | Lender::BinaryHeap
                | Lender::BTreeSet
                | Lender::HashSet
                | Lender::ChunksExact
                | Lender::RChunks
                | Lender::RChunksExact
                | Lender::LinkedList,
            ),
        ) => Parts::Held(Held::All),
        // A `char`'s escape, text's UTF-16 units, escapes and UTF-8 chunks, a byte slice's ASCII
        // escape, a path's components and ancestors, and the process's arguments, variables and
        // the paths a variable lists hold text alone: what they have left of it.
        StdType::Iterated(
            StdIterator::Borrowing(Lender::CharEscapeDebug)
            | StdIterator::CharEscapeDefault
            | StdIterator::AsciiEscapeDefault
            | StdIterator::CharEscapeUnicode
            | StdIterator::StrEscapeDebug
            | StdIterator::StrEscapeDefault
            | StdIterator::StrEscapeUnicode
            | StdIterator::EncodeUtf16
            | StdIterator::EscapeAscii
            | StdIterator::Utf8Chunks
            | StdIterator::CStrBytes
            | StdIterator::PathComponents
            | StdIterator::PathIter
            | StdIterator::PathAncestors
            | StdIterator::Args
            | StdIterator::ArgsOs
            | StdIterator::Vars
            | StdIterator::VarsOs
            | StdIterator::SplitPaths,
        ) => Parts::Own,
        // What lends them mutably is a borrow that changes them in place, and what drains a
        // collection takes from one it borrows mutably, which its drop changes; a directory's
        // entries are read through a stream in this side's own table of them.
        StdType::Iterated(
            StdIterator::Borrowing(
                Lender::ChunksMut
                | Lender::OptionMut
                | Lender::ResultMut
                | Lender::VecDequeMut
                | Lender::MapMut
                | Lender::MapValuesMut
                | Lender::BTreeMapRangeMut
                | Lender::LinkedListMut,
            )
            | StdIterator::SlicePiecesMut
            | StdIterator::ChunkByMut
            | StdIterator::Extracting(_)
            | StdIterator::Draining(
                Drainer::Vec | Drainer::String | Drainer::VecDeque | Drainer::BinaryHeap,
            )
            | StdIterator::HashDrain
            | StdIterator::ReadDir
            | StdIterator::CommandArgs
            | StdIterator::CommandEnvs,
        ) => Parts::Place,
        // An adapter holds the iterators it adapts, the function it calls and what it keeps; a
        // source that repeats a value holds the value, and one that makes its items the function
        // that makes them; a tree's set operation the elements it has left of both sets, and a
        // hash set's those and what builds the hasher it finds by; a reader's iterator the
        // reader; a slice's runs its elements and the function that splits or joins them.
        StdType::Iterated(
            StdIterator::Take
            | StdIterator::Skip
            | StdIterator::StepBy
            | StdIterator::Rev
            | StdIterator::Chain
            | StdIterator::Enumerate
            | StdIterator::Fuse
            | StdIterator::Zip
            | StdIterator::Cycle
            | StdIterator::Cloned
            | StdIterator::Copied
            | StdIterator::Map
            | StdIterator::Filter
            | StdIterator::FilterMap
            | StdIterator::Inspect
            | StdIterator::SkipWhile
            | StdIterator::TakeWhile
            | StdIterator::MapWhile
            | StdIterator::Scan
            | StdIterator::DecodeUtf16
            | StdIterator::Repeat
            | StdIterator::RepeatN
            | StdIterator::Once
            | StdIterator::FromFn
            | StdIterator::Successors
            | StdIterator::OnceWith
            | StdIterator::RepeatWith
            | StdIterator::HashSetDifference
            | StdIterator::HashSetIntersection
            | StdIterator::HashSetUnion
            | StdIterator::HashSetSymmetricDifference
            | StdIterator::IoBytes
            | StdIterator::IoLines
            | StdIterator::IoSplit
            | StdIterator::SlicePieces
            | StdIterator::ChunkBy,
        )
        | StdType::Peekable => Parts::Held(Held::All),
        StdType::Iterated(
            StdIterator::BTreeSetDifference
            | StdIterator::BTreeSetIntersection
            | StdIterator::BTreeSetUnion
            | StdIterator::BTreeSetSymmetricDifference,
        ) => Parts::Held(Held::First(1)),
        StdType::Iterated(StdIterator::Flatten | StdIterator::FlatMap) => {
            Parts::Held(Held::Flattening)
        }
        // What gives up a collection's elements holds those it has left.
        StdType::Iterated(StdIterator::Owning(
            Owner::Vec
            | Owner::Array
            | Owner::Option
            | Owner::Result
            | Owner::VecDeque
            | Owner::BinaryHeap
            | Owner::BTreeSet
            | Owner::HashSet
            | Owner::LinkedList,
        )) => Parts::Held(Held::First(1)),
        StdType::Vec
        | StdType::Box
        | StdType::VecDeque
        | StdType::LinkedList
        | StdType::BinaryHeap
        | StdType::BTreeSet => Parts::Held(Held::First(1)),
        // A map's entries by value, which its iterators hold those they have left of, by value
        // or lent.
        StdType::BTreeMap
        | StdType::HashSet
        | StdType::HashMapIntoIter
        | StdType::MapIntoKeys
        | StdType::MapIntoValues
        | StdType::HashMapIter
        | StdType::MapKeys
        | StdType::MapValues
        | StdType::BTreeMapRange => Parts::Held(Held::First(2)),
        StdType::HashMap => Parts::Held(Held::First(3)),
        StdType::Option
        | StdType::Result
        | StdType::ControlFlow
        | StdType::Pin
        | StdType::Cell
        | StdType::RefCell
        | StdType::UnsafeCell
        | StdType::ManuallyDrop
        | StdType::NonZero
        | StdType::Wrapping
        | StdType::Saturating
        | StdType::Reverse
        | StdType::Range
        | StdType::RangeInclusive
        | StdType::RangeFrom
        | StdType::RangeTo
        | StdType::RangeToInclusive
        | StdType::Bound
        | StdType::Cow
        | StdType::Mutex
        | StdType::RwLock
        | StdType::PoisonError
        | StdType::TryLockError
        | StdType::Poll
        | StdType::Atomic
        | StdType::AssertUnwindSafe
        | StdType::MaybeUninit
        | StdType::SendError
        | StdType::TrySendError
        | StdType::OnceCell
        | StdType::OnceLock
        | StdType::LazyCell
        | StdType::LazyLock
        | StdType::Cursor
        | StdType::IoTake
        | StdType::IoChain
        // What lends a slice's or an option's elements, or windows or chunks of them, holds those
        // it has left.
        | StdType::SliceIter
        | StdType::OptionIter
        | StdType::Windows
        | StdType::Chunks
        // A split of text, or a search of what a pattern matches, holds its pattern beside the
        // text.
        | StdType::StrSplit
        | StdType::Iterated(StdIterator::StrPieces)
        // A buffered reader or writer holds what it wraps beside its buffer.
        | StdType::BufReader
        | StdType::BufWriter
        | StdType::LineWriter
        | StdType::IntoInnerError => Parts::Held(Held::All),
        // A shared pointer, a borrow of a lock, a cell or a collection, a buffer of vectored io
        // that may be changed or one filled from its start, a thread, a channel's end, what wakes a task, and what holds a
        // formatter or a panic's payload are the place they point at, or share one.
        StdType::Rc
        | StdType::IoSliceMut
        | StdType::BorrowedBuf
        | StdType::BorrowedCursor
        | StdType::Weak
        | StdType::MutexGuard
        | StdType::RwLockReadGuard
        | StdType::RwLockWriteGuard
        | StdType::Ref
        | StdType::RefMut
        | StdType::PeekMut
        | StdType::StdoutLock
        | StdType::StderrLock
        | StdType::StdinLock
        | StdType::JoinHandle
        | StdType::ScopedJoinHandle
        | StdType::ThreadScope
        | StdType::Thread
        | StdType::Sender
        | StdType::SyncSender
        | StdType::Receiver
        | StdType::Context
        | StdType::ContextBuilder
        | StdType::Waker
        | StdType::LocalWaker
        | StdType::RawWaker
        | StdType::RawWakerVTable
        | StdType::FmtArguments
        | StdType::FmtArgument
        | StdType::Formatter
        | StdType::DebugStruct
        | StdType::DebugTuple
        | StdType::DebugList
        | StdType::DebugSet
        | StdType::DebugMap
        | StdType::HashEntry(_)
        | StdType::BTreeEntry(_)
        | StdType::VecSplice
        | StdType::SliceIterMut
        | StdType::PanicHookInfo
        // A file is a descriptor in this side's own table of them, and so is a child's pipe,
        // the ends of an anonymous pipe and a descriptor, owned or borrowed.
        | StdType::Fs(FsType::File)
        | StdType::Process(
            ProcessType::Child
            | ProcessType::ChildStdin
            | ProcessType::ChildStdout
            | ProcessType::ChildStderr
            | ProcessType::PipeReader
            | ProcessType::PipeWriter
            | ProcessType::OwnedFd
            | ProcessType::BorrowedFd,
        )
        // A future that has run is the suspended frame of its body, which a generator of this
        // side's holds and no copy can be made of.
        | StdType::Future => Parts::Place,
        StdType::RangeView | StdType::Iterator => Parts::Unnamed,
    }
}
