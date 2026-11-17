//! How each of the standard library's types crosses: as the value it holds, by a codec an island
//! and a worker's message share, or by one only a message has.

use rydshift_ir::std_item::StdType;
use rydshift_ir::std_item::env::EnvType;
use rydshift_ir::std_item::fs::FsType;
use rydshift_ir::std_item::iterator_type::{Lender, Owner, StdIterator};
use rydshift_ir::std_item::path::PathType;

/// How a standard type crosses: as the values it holds, by a codec of the runtime's that is the
/// same both ways, or by one only a worker's message has.
pub(super) enum Carried {
    /// As its first type argument.
    Held,
    Shared(Shared),
    Message(Message),
    Value(Value),
    Uncrossed,
}

/// A standard type an island and a worker's message cross alike.
pub(super) enum Shared {
    String,
    FmtError,
    PhantomData,
    Vec,
    Option,
    /// A `Result`, or a `ControlFlow`, which is held as one.
    Result,
    HashMap,
}

/// A standard type only a worker's message carries.
#[derive(PartialEq, Eq)]
pub(super) enum Message {
    VecDeque,
    LinkedList,
    BinaryHeap,
    HashSet,
    BTreeMap,
    BTreeSet,
    Cell,
    RefCell,
    OnceCell,
    OnceLock,
    /// A lazy cell or lock: the function that makes its value, the value once made, or neither.
    LazyCell,
    LazyLock,
    /// A buffer of vectored io, as the bytes it lends.
    IoSlice,
    Cursor,
    IoTake,
    IoChain,
    Reverse,
    Bound,
    Cow,
    Duration,
    RandomState,
    BuildHasherDefault,
    RangeFull,
    Range,
    RangeInclusive,
    RangeFrom,
    RangeTo,
    RangeToInclusive,
    Ordering,
    /// A thread-local's key, which names the same static on the other side.
    LocalKey,
    /// A buffered reader or writer, as what it wraps, its buffer and where it is in it, and the
    /// errors a writer's `into_inner` gives.
    BufReader,
    BufWriter,
    LineWriter,
    IntoInnerError,
    WriterPanicked,
    /// A file's lock's error, as the error of io it holds.
    FsTryLockError,
    /// What gives up a collection's elements, the runtime's iterator of them: those it has left.
    OwningIter,
    /// What gives up a map's entries, the runtime's iterator of them as pairs.
    MapIntoIter,
    /// A source that repeats a value, or an adapter of stepped iterators, as its own state and
    /// its sources'.
    SteppedIter,
    /// What lends a slice's or an option's elements, or steps through text: what it has left.
    LentIter(Lent),
    /// A map's keys or values by value: the entries it has left.
    MapIntoHalf(Half),
}

/// Which half of each entry a map's iterator by value gives up.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Half {
    Keys,
    Values,
}

/// What a lending iterator yields.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Lent {
    /// A reference to each element it lends.
    Elements,
    /// A reference to each key of a map, to each value, or to both.
    Keys,
    Values,
    Entries,
    /// A slice of the elements for each window or chunk.
    Pieces,
    /// A piece of text: a word or a line.
    TextPieces,
    Chars,
    /// Each character beside the byte it starts at.
    CharIndices,
    Bytes,
}

/// A value of the standard library only a worker's message carries, beside its collections.
pub(super) enum Value {
    Mutex,
    RwLock,
    PoisonError,
    TryLockError,
    Instant,
    SystemTime,
    SystemTimeError,
    DefaultHasher,
    BorrowError,
    BorrowMutError,
    AccessError,
    TryFromCharError,
    CharTryFromError,
    TryFromSliceError,
    /// A `mem::Discriminant`, the integer it holds.
    Discriminant,
    ParseBoolError,
    ParseIntError,
    TryFromIntError,
    ParseFloatError,
    ParseCharError,
    DecodeUtf16Error,
    Utf8Chunk,
    /// Operating-system text or a path, as its bytes; a buffer of either, with its room; and
    /// what a path is made of.
    PathBytes,
    PathBuffer,
    PathComponent,
    PathPrefix,
    PrefixComponent,
    StripPrefixError,
    VarError,
    JoinPathsError,
    /// What of `std::fs` holds values alone: what `stat` gave, a file's type and permissions,
    /// the options of a file and a directory, the times to set, and a directory's entry.
    FsOpenOptions,
    FsMetadata,
    FsFileType,
    FsPermissions,
    FsDirEntry,
    FsDirBuilder,
    FsFileTimes,
    NormalizeError,
    Utf8Error,
    FromUtf8Error,
    IpAddr,
    Ipv4Addr,
    Ipv6Addr,
    SocketAddr,
    SocketAddrV4,
    SocketAddrV6,
    AddrParseError,
    TryReserveError,
    Poll,
    Atomic,
    AssertUnwindSafe,
    /// A `ToLowercase` or a `ToUppercase`.
    CaseMapping,
    MaybeUninit,
    Assume,
    Location,
    Layout,
    ExitCode,
    /// Held as its text: an `FpCategory`, a `TypeId`.
    Text,
    AssertKind,
    Alignment,
    IoErrorKind,
    /// An `io::Error`, as what it holds: a custom error crosses as a trait object.
    IoError,
    AtomicOrdering,
    /// An `Ipv6MulticastScope`, the discriminant it is.
    MulticastScope,
    /// A handle of a standard stream, which holds nothing.
    Stream,
    SeekFrom,
    IoEmpty,
    IoRepeat,
    IoSink,
}

/// How the standard type `standard` crosses.
pub(super) fn carried(standard: StdType) -> Carried {
    match standard {
        // Each is the value it holds.
        StdType::Box
        | StdType::Pin
        | StdType::ManuallyDrop
        | StdType::UnsafeCell
        | StdType::NonZero
        | StdType::Wrapping
        | StdType::Saturating => Carried::Held,
        StdType::String => Carried::Shared(Shared::String),
        StdType::FmtError => Carried::Shared(Shared::FmtError),
        StdType::PhantomData => Carried::Shared(Shared::PhantomData),
        StdType::Vec => Carried::Shared(Shared::Vec),
        StdType::Option => Carried::Shared(Shared::Option),
        StdType::Result | StdType::ControlFlow => Carried::Shared(Shared::Result),
        StdType::HashMap => Carried::Shared(Shared::HashMap),
        StdType::VecDeque => Carried::Message(Message::VecDeque),
        StdType::LinkedList => Carried::Message(Message::LinkedList),
        StdType::BinaryHeap => Carried::Message(Message::BinaryHeap),
        StdType::HashSet => Carried::Message(Message::HashSet),
        StdType::BTreeMap => Carried::Message(Message::BTreeMap),
        StdType::BTreeSet => Carried::Message(Message::BTreeSet),
        StdType::Cell => Carried::Message(Message::Cell),
        StdType::RefCell => Carried::Message(Message::RefCell),
        StdType::OnceCell => Carried::Message(Message::OnceCell),
        StdType::OnceLock => Carried::Message(Message::OnceLock),
        StdType::LazyCell => Carried::Message(Message::LazyCell),
        StdType::LazyLock => Carried::Message(Message::LazyLock),
        StdType::IoSlice => Carried::Message(Message::IoSlice),
        StdType::Cursor => Carried::Message(Message::Cursor),
        StdType::IoTake => Carried::Message(Message::IoTake),
        StdType::IoChain => Carried::Message(Message::IoChain),
        StdType::SeekFrom => Carried::Value(Value::SeekFrom),
        StdType::IoEmpty => Carried::Value(Value::IoEmpty),
        StdType::IoRepeat => Carried::Value(Value::IoRepeat),
        StdType::IoSink => Carried::Value(Value::IoSink),
        StdType::Reverse => Carried::Message(Message::Reverse),
        StdType::Bound => Carried::Message(Message::Bound),
        StdType::Cow => Carried::Message(Message::Cow),
        StdType::Duration => Carried::Message(Message::Duration),
        StdType::RandomState => Carried::Message(Message::RandomState),
        StdType::BuildHasherDefault => Carried::Message(Message::BuildHasherDefault),
        StdType::RangeFull => Carried::Message(Message::RangeFull),
        StdType::Range => Carried::Message(Message::Range),
        StdType::RangeInclusive => Carried::Message(Message::RangeInclusive),
        StdType::RangeFrom => Carried::Message(Message::RangeFrom),
        StdType::RangeTo => Carried::Message(Message::RangeTo),
        StdType::RangeToInclusive => Carried::Message(Message::RangeToInclusive),
        StdType::Ordering => Carried::Message(Message::Ordering),
        StdType::LocalKey => Carried::Message(Message::LocalKey),
        StdType::BufReader => Carried::Message(Message::BufReader),
        StdType::BufWriter => Carried::Message(Message::BufWriter),
        StdType::LineWriter => Carried::Message(Message::LineWriter),
        StdType::IntoInnerError => Carried::Message(Message::IntoInnerError),
        StdType::WriterPanicked => Carried::Message(Message::WriterPanicked),
        StdType::Fs(FsType::TryLockError) => Carried::Message(Message::FsTryLockError),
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
        )) => Carried::Message(Message::OwningIter),
        // What borrows mutably, drains or holds an operating system's handle is a place.
        StdType::Iterated(
            StdIterator::SlicePiecesMut
            | StdIterator::ChunkByMut
            | StdIterator::Draining(_)
            | StdIterator::HashDrain
            | StdIterator::ReadDir
            | StdIterator::Borrowing(
                Lender::ChunksMut
                | Lender::OptionMut
                | Lender::ResultMut
                | Lender::VecDequeMut
                | Lender::MapMut
                | Lender::MapValuesMut
                | Lender::BTreeMapRangeMut
                | Lender::LinkedListMut,
            ),
        ) => Carried::Uncrossed,
        // Every other is copied as the runtime steps it, each part by the codec of its type.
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
            | StdIterator::Flatten
            | StdIterator::FlatMap
            | StdIterator::DecodeUtf16
            | StdIterator::Repeat
            | StdIterator::RepeatN
            | StdIterator::Once
            | StdIterator::Empty
            | StdIterator::FromFn
            | StdIterator::Successors
            | StdIterator::OnceWith
            | StdIterator::RepeatWith
            | StdIterator::BTreeSetRange
            | StdIterator::StrPieces
            | StdIterator::SlicePieces
            | StdIterator::ChunkBy
            | StdIterator::HashSetDifference
            | StdIterator::HashSetIntersection
            | StdIterator::HashSetUnion
            | StdIterator::HashSetSymmetricDifference
            | StdIterator::BTreeSetDifference
            | StdIterator::BTreeSetIntersection
            | StdIterator::BTreeSetUnion
            | StdIterator::BTreeSetSymmetricDifference
            | StdIterator::StrEscapeDebug
            | StdIterator::StrEscapeDefault
            | StdIterator::StrEscapeUnicode
            | StdIterator::CharEscapeDefault
            | StdIterator::CharEscapeUnicode
            | StdIterator::EncodeUtf16
            | StdIterator::EscapeAscii
            | StdIterator::Utf8Chunks
            | StdIterator::PathComponents
            | StdIterator::PathIter
            | StdIterator::PathAncestors
            | StdIterator::Args
            | StdIterator::ArgsOs
            | StdIterator::Vars
            | StdIterator::VarsOs
            | StdIterator::SplitPaths
            | StdIterator::IoBytes
            | StdIterator::IoLines
            | StdIterator::IoSplit
            | StdIterator::Borrowing(
                Lender::Result
                | Lender::VecDeque
                | Lender::BinaryHeap
                | Lender::BTreeSet
                | Lender::HashSet
                | Lender::ChunksExact
                | Lender::RChunks
                | Lender::RChunksExact
                | Lender::LinkedList
                | Lender::CharEscapeDebug,
            ),
        )
        | StdType::Peekable => Carried::Message(Message::SteppedIter),
        StdType::HashMapIntoIter => Carried::Message(Message::MapIntoIter),
        StdType::Mutex => Carried::Value(Value::Mutex),
        StdType::RwLock => Carried::Value(Value::RwLock),
        StdType::PoisonError => Carried::Value(Value::PoisonError),
        StdType::TryLockError => Carried::Value(Value::TryLockError),
        StdType::Instant => Carried::Value(Value::Instant),
        StdType::SystemTime => Carried::Value(Value::SystemTime),
        StdType::SystemTimeError => Carried::Value(Value::SystemTimeError),
        StdType::DefaultHasher => Carried::Value(Value::DefaultHasher),
        StdType::BorrowError => Carried::Value(Value::BorrowError),
        StdType::BorrowMutError => Carried::Value(Value::BorrowMutError),
        StdType::AccessError => Carried::Value(Value::AccessError),
        StdType::TryFromCharError => Carried::Value(Value::TryFromCharError),
        StdType::CharTryFromError => Carried::Value(Value::CharTryFromError),
        StdType::TryFromSliceError => Carried::Value(Value::TryFromSliceError),
        StdType::Discriminant => Carried::Value(Value::Discriminant),
        StdType::ParseBoolError => Carried::Value(Value::ParseBoolError),
        StdType::ParseIntError => Carried::Value(Value::ParseIntError),
        StdType::TryFromIntError => Carried::Value(Value::TryFromIntError),
        StdType::ParseFloatError => Carried::Value(Value::ParseFloatError),
        StdType::ParseCharError => Carried::Value(Value::ParseCharError),
        StdType::DecodeUtf16Error => Carried::Value(Value::DecodeUtf16Error),
        StdType::Utf8Chunk => Carried::Value(Value::Utf8Chunk),
        StdType::Path(path) => Carried::Value(match path {
            PathType::OsStr | PathType::Path | PathType::Display => Value::PathBytes,
            PathType::OsString | PathType::PathBuf => Value::PathBuffer,
            PathType::Component => Value::PathComponent,
            PathType::Prefix => Value::PathPrefix,
            PathType::PrefixComponent => Value::PrefixComponent,
            PathType::StripPrefixError => Value::StripPrefixError,
            PathType::NormalizeError => Value::NormalizeError,
        }),
        StdType::Fs(FsType::OpenOptions) => Carried::Value(Value::FsOpenOptions),
        StdType::Fs(FsType::Metadata) => Carried::Value(Value::FsMetadata),
        StdType::Fs(FsType::FileType) => Carried::Value(Value::FsFileType),
        StdType::Fs(FsType::Permissions) => Carried::Value(Value::FsPermissions),
        StdType::Fs(FsType::DirEntry) => Carried::Value(Value::FsDirEntry),
        StdType::Fs(FsType::DirBuilder) => Carried::Value(Value::FsDirBuilder),
        StdType::Fs(FsType::FileTimes) => Carried::Value(Value::FsFileTimes),
        StdType::Env(env) => Carried::Value(match env {
            EnvType::VarError => Value::VarError,
            EnvType::JoinPathsError => Value::JoinPathsError,
        }),
        StdType::Utf8Error => Carried::Value(Value::Utf8Error),
        StdType::FromUtf8Error => Carried::Value(Value::FromUtf8Error),
        StdType::IpAddr => Carried::Value(Value::IpAddr),
        StdType::Ipv4Addr => Carried::Value(Value::Ipv4Addr),
        StdType::Ipv6Addr => Carried::Value(Value::Ipv6Addr),
        StdType::SocketAddr => Carried::Value(Value::SocketAddr),
        StdType::SocketAddrV4 => Carried::Value(Value::SocketAddrV4),
        StdType::SocketAddrV6 => Carried::Value(Value::SocketAddrV6),
        StdType::AddrParseError => Carried::Value(Value::AddrParseError),
        StdType::Ipv6MulticastScope => Carried::Value(Value::MulticastScope),
        StdType::TryReserveError => Carried::Value(Value::TryReserveError),
        StdType::Poll => Carried::Value(Value::Poll),
        StdType::Atomic => Carried::Value(Value::Atomic),
        StdType::AssertUnwindSafe => Carried::Value(Value::AssertUnwindSafe),
        StdType::MaybeUninit => Carried::Value(Value::MaybeUninit),
        StdType::Assume => Carried::Value(Value::Assume),
        StdType::PanicLocation => Carried::Value(Value::Location),
        StdType::Layout => Carried::Value(Value::Layout),
        StdType::ExitCode => Carried::Value(Value::ExitCode),
        StdType::FpCategory => Carried::Value(Value::Text),
        StdType::TypeId => Carried::Value(Value::Text),
        StdType::AssertKind => Carried::Value(Value::AssertKind),
        StdType::Alignment => Carried::Value(Value::Alignment),
        StdType::IoErrorKind => Carried::Value(Value::IoErrorKind),
        StdType::IoError => Carried::Value(Value::IoError),
        StdType::AtomicOrdering => Carried::Value(Value::AtomicOrdering),
        StdType::Stdout => Carried::Value(Value::Stream),
        StdType::Stderr => Carried::Value(Value::Stream),
        StdType::Stdin => Carried::Value(Value::Stream),
        StdType::CharToLowercase => Carried::Value(Value::CaseMapping),
        StdType::CharToUppercase => Carried::Value(Value::CaseMapping),
        StdType::SliceIter | StdType::OptionIter => Carried::Message(Message::LentIter(Lent::Elements)),
        StdType::MapKeys => Carried::Message(Message::LentIter(Lent::Keys)),
        StdType::MapValues => Carried::Message(Message::LentIter(Lent::Values)),
        StdType::HashMapIter | StdType::BTreeMapRange => Carried::Message(Message::LentIter(Lent::Entries)),
        StdType::Windows | StdType::Chunks => Carried::Message(Message::LentIter(Lent::Pieces)),
        StdType::SplitWhitespace | StdType::Lines | StdType::StrSplit => {
            Carried::Message(Message::LentIter(Lent::TextPieces))
        }
        StdType::MapIntoKeys => Carried::Message(Message::MapIntoHalf(Half::Keys)),
        StdType::MapIntoValues => Carried::Message(Message::MapIntoHalf(Half::Values)),
        StdType::Chars => Carried::Message(Message::LentIter(Lent::Chars)),
        StdType::CharIndices => Carried::Message(Message::LentIter(Lent::CharIndices)),
        StdType::Bytes => Carried::Message(Message::LentIter(Lent::Bytes)),
        StdType::SliceIterMut
        | StdType::Rc
        | StdType::Weak
        | StdType::MutexGuard
        | StdType::RwLockReadGuard
        | StdType::RwLockWriteGuard
        | StdType::Ref
        | StdType::RefMut
        | StdType::FmtArguments
        | StdType::FmtArgument
        | StdType::Future
        | StdType::Context
        | StdType::Waker
        | StdType::RangeView
        | StdType::VecSplice
        | StdType::Formatter
        | StdType::DebugStruct
        | StdType::DebugTuple
        | StdType::DebugList
        | StdType::DebugSet
        | StdType::DebugMap
        | StdType::PeekMut
        | StdType::HashEntry(_)
        | StdType::BTreeEntry(_)
        | StdType::JoinHandle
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
        // A file is a descriptor in this side's own table of them.
        | StdType::Fs(FsType::File)
        | StdType::IoSliceMut
        | StdType::BorrowedBuf
        | StdType::BorrowedCursor
        | StdType::StdoutLock
        | StdType::StdinLock
        | StdType::StderrLock
        | StdType::PanicHookInfo
        | StdType::Iterator => Carried::Uncrossed,
    }
}
