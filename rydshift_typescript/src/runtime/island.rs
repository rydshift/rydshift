//! The members of the runtime's `Island` namespace, and what the runtime gives an island.

/// The name the module that loads a crate's island exports it under.
pub const ISLAND_BINDING: &str = "island";

mod names;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum IslandMember {
    Call,
    Load,
    /// The load of a binary's island, which is the program's.
    Claim,
    /// What the arguments of a call in bytes are written into.
    Begin,
    /// The same, for a function that reads addresses: text it lends crosses with where it lies.
    BeginPlacing,
    /// The writer begun, noting where it writes each shared reference whose address the crate
    /// reads, for the answer to give back the one it was lent (`LentValues`).
    GivingLentValues,
    /// A shared reference whose address the crate reads nowhere, in an answer that says where each
    /// refers.
    Passed,
    /// A shared reference to an object, which is that object.
    Referred,
    /// A slice lent, which a reference given back may be into.
    LentRun,
    /// The call in bytes itself, which gives its answer to read.
    Send,
    /// The same, for a function that is lent values to change.
    SendChanging,
    /// Names a value lent to change whose changes go home once the values the call gives that
    /// borrow it are gone (`IslandExport::goes_home`).
    GoesHome,
    HomeNamed,
    ChangesGoHome,
    /// The check that an answer was read to its end.
    Finish,
    /// What a call of a generic export hands its proxies (`island/proxies.ts`).
    Proxies,
    /// The holder of the values of one slot of a generic export.
    ProxySlot,
    /// The entries of the implementations of a generic export's slots.
    ProxyTypes,
    /// A value of the program's handed to a proxy, which the island then owns.
    ProxyOwned,
    /// A value of the program's lent to a proxy.
    ProxyShared,
    /// A mutable reference to a value of the program's lent to a proxy.
    ProxyMutable,
    /// A reference a proxied method gives back: the receiver, or a value lent to a proxy.
    ProxyReferenced,
    /// A mutable reference a proxied method gives back, as `ProxyReferenced` is.
    ProxyReferencedMutable,
    /// An option a proxied method gives back: whether it holds a value, then the value.
    ProxyOptional,
    /// What a proxied method leaves of each value the island lent it to change.
    ProxyLeft,
    /// A value of the program's a proxy gives back, by its entry or the one the island writes.
    ProxyMoved,
    /// A shared reference to a value a proxy holds.
    ProxyRead,
    /// A mutable reference to a value a proxy holds.
    ProxyChanged,
    /// The end of the call a generic export's proxies were made for.
    ProxiesEnd,
    /// Names the type of a codec written out in place.
    Of,
    /// The codec of a type that holds itself, handed the codec it makes.
    Recursive,
    /// A codec a module declares once, made the first time it is used.
    Lazy,
    Text,
    /// A `&str` of a crate that reads the addresses of text, the `Ref` of where it lies.
    PlacedText,
    /// A shared reference of a crate that reads the addresses of what it refers to, its `Ref`.
    Addressed,
    String,
    RustString,
    /// A `Box<str>` of a crate that reads the addresses of text, the cell of its text.
    BoxedText,
    /// A box that is a cell, by the codec of what it holds.
    Boxed,
    Unit,
    Vec,
    OwnedVec,
    Array,
    Option,
    Result,
    /// A mutable reference inside another value, as the place it holds, the object it is, the
    /// vector it is, or a slice.
    Changing,
    ChangingObject,
    ChangingKept,
    ChangingVec,
    ChangingSlice,
    /// The end of a call of a generic function at an instance the island has no export of.
    Unmade,
    /// What the parameter just written lends to change inside it, and what reads it back.
    Changes,
    Changed,
    /// The places a parameter lends to change, the place of one lent itself, the answer that
    /// is a mutable reference into one, and the parts of a struct's or an enum's value.
    LentPlaces,
    LentPlace,
    Placed,
    FieldPart,
    VariantPart,
    /// An enum of no fields, by the names of its variants.
    Names,
    /// An enum, by what reads each of its variants.
    Variant,
    WriteVariant,
    /// A value that stays in the island, as the handle it is held by.
    Handle,
    /// A value of a `Copy` type that stays in the island, which the program holds until it no
    /// longer reaches it.
    CopiedHandle,
    /// The copy of a value of a `Copy` type that stays in the island.
    CopyHandle,
    /// A slice of values that stay in the island, as where its elements are and how many.
    HandleElements,
    /// A value that stays in the island and whose size only a pointer to it knows, as the
    /// address and the metadata it is held by.
    WideHandle,
    /// The drop of a value that stays in the island.
    Release,
    /// A formatter lent to the island, as how it formats.
    Formatter,
    LentFormatter,
    /// Buffers of vectored io the island lends the program to read into.
    LentIoSlices,
    LentWhere,
    LentRowWhere,
    /// The call of an island function that tracks its caller, at the program's call.
    Tracked,
    /// What the island wrote to a formatter it was lent, written where that formatter writes.
    Formatted,
    /// `core::fmt::Error`.
    FmtError,
    // What only a worker's messages carry (`island/messages.ts`).
    VecDeque,
    LinkedList,
    BinaryHeap,
    /// A hash map copied bucket for bucket.
    HashMap,
    HashSet,
    BtreeMap,
    BtreeSet,
    Cell,
    RefCell,
    OnceCell,
    OnceLock,
    LazyCell,
    LazyLock,
    Cursor,
    SeekFrom,
    IoEmpty,
    IoRepeat,
    IoSink,
    IoTake,
    IoChain,
    Reverse,
    Duration,
    RandomState,
    BuildHasherDefault,
    RangeFull,
    Range,
    RangeInclusive,
    RangeFrom,
    RangeTo,
    RangeToInclusive,
    Bound,
    Cow,
    Never,
    /// The codec of a function value of a message, which crosses as its key.
    FunctionValue,
    /// What registers a function the module makes a value of, or a thread-local's key it
    /// declares, under its key.
    RegisterValue,
    InstanceValue,
    RegisterMaker,
    RegisterMadeClosure,
    RegisterMadeValues,
    FoldCodec,
    TabledCodec,
    SetTabledCodecs,
    UnreadCodec,
    /// The codec of a thread-local's key in a message, which crosses as its key.
    LocalKey,
    /// What registers how a trait object made at one place crosses a message.
    RegisterObject,
    /// What registers how the crate's island writes a payload of an `io::Error` it gives as its
    /// value.
    RegisterPayload,
    /// The codec of a trait object in a message: its place's key, then its value.
    DynObject,
    /// The codec of an `io::Error` in a message.
    IoError,
    /// The codecs of an `io::Error`, of an error trait object given back by reference, and of
    /// text that is not UTF-8, that cross to an island.
    IslandIoError,
    IslandErrorObject,
    /// The codec of a trait object in an allocation the program shares with an island, and what
    /// the program's function of the trait object makes it of.
    IslandObject,
    ObjectShares,
    IslandFromUtf8Error,
    /// The codecs of an `Rc` or an `Arc` the program shares with an island, of a weak reference
    /// to what either holds and of a cell both reach, and the codec of what a shared reference
    /// lends one for a call, which may hold any of them.
    Shared,
    Weak,
    LinkedCell,
    LinkedRefCell,
    /// The codecs of the other cells an island and the program reach by number.
    LinkedOnce,
    LinkedMutex,
    LinkedRwLock,
    LinkedAtomic,
    Lending,
    /// The codecs of the buffered readers and writers in a message.
    BufReader,
    BufWriter,
    LineWriter,
    IntoInnerError,
    WriterPanicked,
    /// The codec of a file's lock's error in a message.
    FsTryLockError,
    /// The codec of an iterator that gives up a collection's elements, in a message.
    ArrayIter,
    /// The codec of a stepped iterator, by its kind as the program runs, and what it is handed
    /// of the items it yields.
    SteppedIter,
    Items,
    /// The codecs of the adapters whose sources yield other items: `Zip`, `Enumerate` by how
    /// the crate holds `usize`, `Cloned` and `Copied`.
    Zipped,
    Enumerated,
    EnumeratedWide,
    EnumeratedCrossed,
    ClonedItems,
    CopiedItems,
    CharIndicesCrossed,
    /// The codecs of a map's keys and values by value.
    MapKeys,
    MapValues,
    /// The codec of the searches of text a stepped iterator of pieces of text may be.
    TextSplits,
    /// The codecs of a search's match indices, by how the crate holds `usize`.
    MatchIndices,
    MatchIndicesWide,
    MatchIndicesCrossed,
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
    Discriminant,
    ParseBoolError,
    ParseIntError,
    TryFromIntError,
    ParseFloatError,
    ParseCharError,
    DecodeUtf16Error,
    Utf8Chunk,
    OsBytes,
    OsBuffer,
    PathComponent,
    PathPrefix,
    PrefixComponent,
    StripPrefixError,
    VarError,
    JoinPathsError,
    CBytes,
    NulError,
    FromVecWithNulError,
    IntoStringError,
    FromBytesWithNulError,
    FromBytesUntilNulError,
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
    CaseMapping,
    MaybeUninit,
    Assume,
    Location,
    Layout,
    /// The codec of a type generic code is handed, with the records a collection keyed by it keeps.
    CodecOf,
}
