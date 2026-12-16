//! How each standard type crosses.

use rydshift_ir::std_item::StdType;
use rydshift_ir::std_item::c_str::CStrType;
use rydshift_ir::std_item::env::EnvType;
use rydshift_ir::std_item::fs::FsType;
use rydshift_ir::std_item::iterator_type::{Lender, Owner, StdIterator};
use rydshift_ir::std_item::path::PathType;

use super::{Carried, Half, Lent, Linked, Message, Shared, Value};

/// How the standard type `standard` crosses.
pub(in super::super) fn carried(standard: StdType) -> Carried {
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
        StdType::VecDeque => Carried::Shared(Shared::VecDeque),
        StdType::LinkedList => Carried::Shared(Shared::LinkedList),
        StdType::BinaryHeap => Carried::Shared(Shared::BinaryHeap),
        StdType::HashSet => Carried::Shared(Shared::HashSet),
        StdType::BTreeMap => Carried::Shared(Shared::BTreeMap),
        StdType::BTreeSet => Carried::Shared(Shared::BTreeSet),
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
        StdType::Reverse => Carried::Shared(Shared::Reverse),
        StdType::Bound => Carried::Shared(Shared::Bound),
        StdType::Cow => Carried::Shared(Shared::Cow),
        StdType::Duration => Carried::Shared(Shared::Duration),
        StdType::RandomState => Carried::Shared(Shared::RandomState),
        StdType::BuildHasherDefault => Carried::Shared(Shared::BuildHasherDefault),
        StdType::RangeFull => Carried::Shared(Shared::RangeFull),
        StdType::Range => Carried::Shared(Shared::Range),
        StdType::RangeInclusive => Carried::Shared(Shared::RangeInclusive),
        StdType::RangeFrom => Carried::Shared(Shared::RangeFrom),
        StdType::RangeTo => Carried::Shared(Shared::RangeTo),
        StdType::RangeToInclusive => Carried::Shared(Shared::RangeToInclusive),
        StdType::Ordering => Carried::Shared(Shared::Ordering),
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
            | StdIterator::Extracting(_)
            | StdIterator::Draining(_)
            | StdIterator::HashDrain
            | StdIterator::ReadDir
            | StdIterator::CommandArgs
            | StdIterator::CommandEnvs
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
            | StdIterator::AsciiEscapeDefault
            | StdIterator::CharEscapeUnicode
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
        StdType::Path(path) => match path {
            PathType::OsStr | PathType::Path => Carried::Shared(Shared::OsBytes),
            PathType::OsString | PathType::PathBuf => Carried::Shared(Shared::OsBuffer),
            PathType::Display => Carried::Value(Value::PathBytes),
            PathType::Component => Carried::Value(Value::PathComponent),
            PathType::Prefix => Carried::Value(Value::PathPrefix),
            PathType::PrefixComponent => Carried::Value(Value::PrefixComponent),
            PathType::StripPrefixError => Carried::Value(Value::StripPrefixError),
            PathType::NormalizeError => Carried::Value(Value::NormalizeError),
        },
        StdType::Fs(FsType::OpenOptions) => Carried::Value(Value::FsOpenOptions),
        StdType::Fs(FsType::Metadata) => Carried::Value(Value::FsMetadata),
        StdType::Fs(FsType::FileType) => Carried::Value(Value::FsFileType),
        StdType::Fs(FsType::Permissions) => Carried::Value(Value::FsPermissions),
        StdType::Fs(FsType::DirEntry) => Carried::Value(Value::FsDirEntry),
        StdType::Fs(FsType::DirBuilder) => Carried::Value(Value::FsDirBuilder),
        StdType::Fs(FsType::FileTimes) => Carried::Value(Value::FsFileTimes),
        StdType::CStr(text) => Carried::Value(match text {
            CStrType::CStr | CStrType::CString | CStrType::Display => Value::CBytes,
            CStrType::NulError => Value::NulError,
            CStrType::FromVecWithNulError => Value::FromVecWithNulError,
            CStrType::IntoStringError => Value::IntoStringError,
            CStrType::FromBytesWithNulError => Value::FromBytesWithNulError,
            CStrType::FromBytesUntilNulError => Value::FromBytesUntilNulError,
        }),
        StdType::Env(env) => Carried::Value(match env {
            EnvType::VarError => Value::VarError,
            EnvType::JoinPathsError => Value::JoinPathsError,
        }),
        StdType::Utf8Error => Carried::Value(Value::Utf8Error),
        StdType::FromUtf8Error => Carried::Value(Value::FromUtf8Error),
        StdType::IpAddr => Carried::Shared(Shared::IpAddr),
        StdType::Ipv4Addr => Carried::Shared(Shared::Ipv4Addr),
        StdType::Ipv6Addr => Carried::Shared(Shared::Ipv6Addr),
        StdType::SocketAddr => Carried::Shared(Shared::SocketAddr),
        StdType::SocketAddrV4 => Carried::Shared(Shared::SocketAddrV4),
        StdType::SocketAddrV6 => Carried::Shared(Shared::SocketAddrV6),
        StdType::AddrParseError => Carried::Value(Value::AddrParseError),
        StdType::Ipv6MulticastScope => Carried::Value(Value::MulticastScope),
        StdType::TryReserveError => Carried::Value(Value::TryReserveError),
        StdType::Poll => Carried::Shared(Shared::Poll),
        StdType::Atomic => Carried::Value(Value::Atomic),
        StdType::AssertUnwindSafe => Carried::Value(Value::AssertUnwindSafe),
        StdType::MaybeUninit => Carried::Value(Value::MaybeUninit),
        StdType::Assume => Carried::Value(Value::Assume),
        StdType::PanicLocation => Carried::Value(Value::Location),
        StdType::Layout => Carried::Value(Value::Layout),
        StdType::ExitCode => Carried::Value(Value::ExitCode),
        StdType::FpCategory | StdType::IntErrorKind => Carried::Value(Value::Text),
        StdType::LayoutError => Carried::Value(Value::Stream),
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
        StdType::Rc => Carried::Linked(Linked::Strong),
        StdType::Weak => Carried::Linked(Linked::Weak),
        StdType::SliceIterMut
        | StdType::MutexGuard
        | StdType::RwLockReadGuard
        | StdType::RwLockWriteGuard
        | StdType::Ref
        | StdType::RefMut
        | StdType::FmtArguments
        | StdType::FmtArgument
        | StdType::Future
        | StdType::Context
        | StdType::ContextBuilder
        | StdType::Waker
        | StdType::LocalWaker
        | StdType::RawWaker
        | StdType::RawWakerVTable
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
        // A child process is run by the side that builds its command.
        | StdType::Process(_)
        | StdType::IoSliceMut
        | StdType::BorrowedBuf
        | StdType::BorrowedCursor
        | StdType::StdoutLock
        | StdType::StdinLock
        | StdType::StderrLock
        | StdType::PanicHookInfo
        // What of `proc_macro` is no thread's but the one that made it.
        | StdType::ProcMacro(_)
        // A `Once`'s state is the side's whose code reads it.
        | StdType::Once
        | StdType::OnceState
        | StdType::Iterator => Carried::Uncrossed,
    }
}
