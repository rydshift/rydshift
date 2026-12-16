//! How each of the standard library's types crosses: as the value it holds, by a codec an island
//! and a worker's message share, or by one only a message has.

pub(super) mod standard;

/// How a standard type crosses: as the values it holds, by a codec of the runtime's that is the
/// same both ways, or by one only a worker's message has.
pub(super) enum Carried {
    /// As its first type argument.
    Held,
    Shared(Shared),
    Message(Message),
    Value(Value),
    /// A reference to an allocation an island and the program share, which a worker's message does
    /// not carry.
    Linked(Linked),
    Uncrossed,
}

/// A reference to an `Rc`'s or an `Arc`'s allocation.
pub(super) enum Linked {
    Strong,
    Weak,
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
    HashSet,
    /// The default randomized state of a hash map: its keys.
    RandomState,
    BTreeMap,
    BTreeSet,
    VecDeque,
    LinkedList,
    BinaryHeap,
    Reverse,
    Bound,
    Poll,
    BuildHasherDefault,
    RangeFull,
    RangeInclusive,
    RangeFrom,
    RangeTo,
    RangeToInclusive,
    /// Text of the operating system or a path, borrowed: its bytes.
    OsBytes,
    /// An `OsString` or a `PathBuf`: its bytes and the room they grow in.
    OsBuffer,
    /// A `Cow`, which an island only gives back.
    Cow,
    /// A `Range`: its start, then its end.
    Range,
    /// An `Ordering`: the number of its variant.
    Ordering,
    /// A `Duration`: its seconds and its nanoseconds.
    Duration,
    IpAddr,
    Ipv4Addr,
    Ipv6Addr,
    SocketAddr,
    SocketAddrV4,
    SocketAddrV6,
}

/// A standard type only a worker's message carries.
#[derive(PartialEq, Eq)]
pub(super) enum Message {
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
    /// A path's `Display`, as the path's bytes, and what a path is made of.
    PathBytes,
    PathComponent,
    PathPrefix,
    PrefixComponent,
    StripPrefixError,
    VarError,
    JoinPathsError,
    /// A C string, as its bytes with the nul, and the errors of making one.
    CBytes,
    NulError,
    FromVecWithNulError,
    IntoStringError,
    FromBytesWithNulError,
    FromBytesUntilNulError,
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
    AddrParseError,
    TryReserveError,
    Atomic,
    AssertUnwindSafe,
    /// A `ToLowercase` or a `ToUppercase`.
    CaseMapping,
    MaybeUninit,
    Assume,
    Location,
    Layout,
    ExitCode,
    /// Held as its text: an `FpCategory`, an `IntErrorKind`, a `TypeId`.
    Text,
    AssertKind,
    Alignment,
    IoErrorKind,
    /// An `io::Error`, as what it holds: a custom error crosses as a trait object.
    IoError,
    AtomicOrdering,
    /// An `Ipv6MulticastScope`, the discriminant it is.
    MulticastScope,
    /// A handle of a standard stream, or a `LayoutError`, which holds nothing.
    Stream,
    SeekFrom,
    IoEmpty,
    IoRepeat,
    IoSink,
}

impl Message {
    /// Whether what crosses is an iterator, whose codec makes the runtime's adapter of its kind.
    pub(super) fn is_iterator(&self) -> bool {
        matches!(
            self,
            Self::OwningIter
                | Self::MapIntoIter
                | Self::SteppedIter
                | Self::LentIter(_)
                | Self::MapIntoHalf(_)
        )
    }
}
