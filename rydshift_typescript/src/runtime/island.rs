//! The members of the runtime's `Island` namespace, and what the runtime gives an island.

use rydshift_ir::island::home::Scalar;
use rydshift_ir::types::{FloatType, IntType};

use crate::decisions::IntegerHolding;
use crate::island::wasm::HostImport;

/// The name the module that loads a crate's island exports it under.
pub const ISLAND_BINDING: &str = "island";

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum IslandMember {
    Call,
    Load,
    /// The load of a binary's island, which is the program's.
    Claim,
    /// What the arguments of a call in bytes are written into.
    Begin,
    /// The call in bytes itself, which gives its answer to read.
    Send,
    /// The same, for a function that is lent values to change.
    SendChanging,
    /// The check that an answer was read to its end.
    Finish,
    /// Names the type of a codec written out in place.
    Of,
    Text,
    String,
    RustString,
    Unit,
    Vec,
    OwnedVec,
    HashMap,
    Array,
    Option,
    Result,
    /// An enum of no fields, by the names of its variants.
    Names,
    /// An enum, by what reads each of its variants.
    Variant,
    WriteVariant,
    /// A value that stays in the island, as the handle it is held by.
    Handle,
    /// The drop of a value that stays in the island.
    Release,
    /// A formatter lent to the island, as how it formats.
    Formatter,
    /// What the island wrote to a formatter it was lent, written where that formatter writes.
    Formatted,
    /// `core::fmt::Error`.
    FmtError,
    // What only a worker's messages carry (`island/messages.ts`).
    VecDeque,
    LinkedList,
    BinaryHeap,
    /// A hash map copied bucket for bucket.
    CopiedHashMap,
    CopiedHashSet,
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
    /// The codec of a thread-local's key in a message, which crosses as its key.
    LocalKey,
    /// What registers how a trait object made at one place crosses a message.
    RegisterObject,
    /// The codec of a trait object in a message: its place's key, then its value.
    DynObject,
    /// The codec of an `io::Error` in a message.
    IoError,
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

impl IslandMember {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Call => "call",
            Self::Load => "load",
            Self::Claim => "claim",
            Self::Begin => "begin",
            Self::Send => "send",
            Self::SendChanging => "sendChanging",
            Self::Finish => "finish",
            Self::Of => "of",
            Self::Text => "text",
            Self::String => "string",
            Self::RustString => "rustString",
            Self::Unit => "unit",
            Self::Vec => "vec",
            Self::OwnedVec => "ownedVec",
            Self::HashMap => "hashMap",
            Self::Array => "array",
            Self::Option => "option",
            Self::Result => "result",
            Self::Names => "names",
            Self::Variant => "variant",
            Self::WriteVariant => "writeVariant",
            Self::Handle => "handle",
            Self::Release => "release",
            Self::Formatter => "formatter",
            Self::Formatted => "formatted",
            Self::FmtError => "fmtError",
            Self::VecDeque => "vecDeque",
            Self::LinkedList => "linkedList",
            Self::BinaryHeap => "binaryHeap",
            Self::CopiedHashMap => "copiedHashMap",
            Self::CopiedHashSet => "copiedHashSet",
            Self::BtreeMap => "btreeMap",
            Self::BtreeSet => "btreeSet",
            Self::Cell => "cell",
            Self::RefCell => "refCell",
            Self::OnceCell => "onceCell",
            Self::OnceLock => "onceLock",
            Self::LazyCell => "lazyCell",
            Self::LazyLock => "lazyLock",
            Self::Cursor => "cursor",
            Self::SeekFrom => "seekFrom",
            Self::IoEmpty => "ioEmpty",
            Self::IoRepeat => "ioRepeat",
            Self::IoSink => "ioSink",
            Self::IoTake => "ioTake",
            Self::IoChain => "ioChain",
            Self::Reverse => "reverse",
            Self::Duration => "duration",
            Self::RandomState => "randomState",
            Self::BuildHasherDefault => "buildHasherDefault",
            Self::RangeFull => "rangeFull",
            Self::Range => "range",
            Self::RangeInclusive => "rangeInclusive",
            Self::RangeFrom => "rangeFrom",
            Self::RangeTo => "rangeTo",
            Self::RangeToInclusive => "rangeToInclusive",
            Self::Bound => "bound",
            Self::Cow => "cow",
            Self::Never => "never",
            Self::FunctionValue => "functionValue",
            Self::RegisterValue => "registerValue",
            Self::InstanceValue => "instanceValue",
            Self::RegisterMaker => "registerMaker",
            Self::RegisterMadeClosure => "registerMadeClosure",
            Self::RegisterMadeValues => "registerMadeValues",
            Self::FoldCodec => "foldCodec",
            Self::TabledCodec => "tabledCodec",
            Self::SetTabledCodecs => "setTabledCodecs",
            Self::LocalKey => "localKey",
            Self::RegisterObject => "registerObject",
            Self::DynObject => "dynObject",
            Self::IoError => "ioError",
            Self::BufReader => "bufReader",
            Self::BufWriter => "bufWriter",
            Self::LineWriter => "lineWriter",
            Self::IntoInnerError => "intoInnerError",
            Self::WriterPanicked => "writerPanicked",
            Self::FsTryLockError => "fsTryLockError",
            Self::ArrayIter => "arrayIter",
            Self::SteppedIter => "steppedIter",
            Self::Items => "items",
            Self::Zipped => "zipped",
            Self::Enumerated => "enumerated",
            Self::EnumeratedWide => "enumeratedWide",
            Self::EnumeratedCrossed => "enumeratedCrossed",
            Self::ClonedItems => "clonedItems",
            Self::CopiedItems => "copiedItems",
            Self::CharIndicesCrossed => "charIndicesCrossed",
            Self::MapKeys => "mapKeys",
            Self::MapValues => "mapValues",
            Self::TextSplits => "textSplits",
            Self::MatchIndices => "matchIndices",
            Self::MatchIndicesWide => "matchIndicesWide",
            Self::MatchIndicesCrossed => "matchIndicesCrossed",
            Self::Mutex => "mutex",
            Self::RwLock => "rwLock",
            Self::PoisonError => "poisonError",
            Self::TryLockError => "tryLockError",
            Self::Instant => "instant",
            Self::SystemTime => "systemTime",
            Self::SystemTimeError => "systemTimeError",
            Self::DefaultHasher => "defaultHasher",
            Self::BorrowError => "borrowError",
            Self::BorrowMutError => "borrowMutError",
            Self::AccessError => "accessError",
            Self::TryFromCharError => "tryFromCharError",
            Self::CharTryFromError => "charTryFromError",
            Self::TryFromSliceError => "tryFromSliceError",
            Self::Discriminant => "discriminant",
            Self::ParseBoolError => "parseBoolError",
            Self::ParseIntError => "parseIntError",
            Self::TryFromIntError => "tryFromIntError",
            Self::ParseFloatError => "parseFloatError",
            Self::ParseCharError => "parseCharError",
            Self::DecodeUtf16Error => "decodeUtf16Error",
            Self::Utf8Chunk => "utf8Chunk",
            Self::OsBytes => "osBytes",
            Self::OsBuffer => "osBuffer",
            Self::PathComponent => "pathComponent",
            Self::PathPrefix => "pathPrefix",
            Self::PrefixComponent => "prefixComponent",
            Self::StripPrefixError => "stripPrefixError",
            Self::VarError => "varError",
            Self::FsOpenOptions => "openOptions",
            Self::FsMetadata => "metadata",
            Self::FsFileType => "fileType",
            Self::FsPermissions => "permissions",
            Self::FsDirEntry => "dirEntry",
            Self::FsDirBuilder => "dirBuilder",
            Self::FsFileTimes => "fileTimes",
            Self::JoinPathsError => "joinPathsError",
            Self::NormalizeError => "normalizeError",
            Self::Utf8Error => "utf8Error",
            Self::FromUtf8Error => "fromUtf8Error",
            Self::IpAddr => "ipAddr",
            Self::Ipv4Addr => "ipv4Addr",
            Self::Ipv6Addr => "ipv6Addr",
            Self::SocketAddr => "socketAddr",
            Self::SocketAddrV4 => "socketAddrV4",
            Self::SocketAddrV6 => "socketAddrV6",
            Self::AddrParseError => "addrParseError",
            Self::TryReserveError => "tryReserveError",
            Self::Poll => "poll",
            Self::Atomic => "atomic",
            Self::AssertUnwindSafe => "assertUnwindSafe",
            Self::CaseMapping => "caseMapping",
            Self::MaybeUninit => "maybeUninit",
            Self::Assume => "assume",
            Self::Location => "location",
            Self::Layout => "layout",
            Self::CodecOf => "codecOf",
        }
    }
}

/// The module an island takes its system interface from.
const WASI_MODULE: &str = "wasi_snapshot_preview1";

/// A function of the system interface the runtime gives an island.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum WasiFunction {
    ClockTimeGet,
    EnvironGet,
    EnvironSizesGet,
    FdClose,
    FdPrestatDirName,
    FdPrestatGet,
    FdSeek,
    FdWrite,
    /// Waiting for a time, which is how a thread sleeps.
    PollOneoff,
    ProcExit,
    SchedYield,
}

impl WasiFunction {
    pub const ALL: [Self; 11] = [
        Self::ClockTimeGet,
        Self::EnvironGet,
        Self::EnvironSizesGet,
        Self::FdClose,
        Self::FdPrestatDirName,
        Self::FdPrestatGet,
        Self::FdSeek,
        Self::FdWrite,
        Self::PollOneoff,
        Self::ProcExit,
        Self::SchedYield,
    ];

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::ClockTimeGet => "clock_time_get",
            Self::EnvironGet => "environ_get",
            Self::EnvironSizesGet => "environ_sizes_get",
            Self::FdClose => "fd_close",
            Self::FdPrestatDirName => "fd_prestat_dir_name",
            Self::FdPrestatGet => "fd_prestat_get",
            Self::FdSeek => "fd_seek",
            Self::FdWrite => "fd_write",
            Self::PollOneoff => "poll_oneoff",
            Self::ProcExit => "proc_exit",
            Self::SchedYield => "sched_yield",
        }
    }
}

/// What the runtime gives an island compiled for threads, beside the system interface.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ThreadImport {
    /// The memory every thread of the island shares, which is made for it.
    Memory,
    /// `wasi-threads`' start of a thread, as a worker.
    Spawn,
}

impl ThreadImport {
    pub const ALL: [Self; 2] = [Self::Memory, Self::Spawn];

    pub const fn module(self) -> &'static str {
        match self {
            Self::Memory => "env",
            Self::Spawn => "wasi",
        }
    }

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Memory => "memory",
            Self::Spawn => "thread-spawn",
        }
    }
}

/// Everything the runtime gives an island that asks for it.
pub fn host_imports() -> Vec<HostImport> {
    WasiFunction::ALL
        .iter()
        .map(|function| HostImport {
            module: WASI_MODULE.to_owned(),
            name: function.as_str().to_owned(),
        })
        .chain(ThreadImport::ALL.iter().map(|import| HostImport {
            module: import.module().to_owned(),
            name: import.as_str().to_owned(),
        }))
        .collect()
}

/// What a codec does: hand a value to an island as itself and read its answer, or write a
/// value as bytes and read one from them.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum CodecMethod {
    Lower,
    Lift,
    Encode,
    Decode,
}

impl CodecMethod {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Lower => "lower",
            Self::Lift => "lift",
            Self::Encode => "encode",
            Self::Decode => "decode",
        }
    }
}

/// The codec of a scalar in the namespace, for a program holding its integers as `holding`. A
/// value as wide as a pointer is 64 bits in an island, as where its crate was analysed, and
/// crosses as one held the program's way. One of 128 bits has a codec that writes and reads it
/// as bytes only.
pub const fn codec(scalar: Scalar, holding: IntegerHolding) -> &'static str {
    let number = matches!(holding, IntegerHolding::Number);
    match scalar {
        Scalar::Bool => "bool",
        Scalar::Char => "char",
        Scalar::Int(IntType::I8) => "i8",
        Scalar::Int(IntType::I16) => "i16",
        Scalar::Int(IntType::I32) => "i32",
        Scalar::Int(IntType::I64) if number => "i64Number",
        Scalar::Int(IntType::I64) => "i64",
        Scalar::Int(IntType::U8) => "u8",
        Scalar::Int(IntType::U16) => "u16",
        Scalar::Int(IntType::U32) => "u32",
        Scalar::Int(IntType::U64) if number => "u64Number",
        Scalar::Int(IntType::U64) => "u64",
        Scalar::Float(FloatType::F32) => "f32",
        Scalar::Float(FloatType::F64) => "f64",
        Scalar::Int(IntType::I128) if number => "i128Number",
        Scalar::Int(IntType::I128) => "i128",
        Scalar::Int(IntType::U128) if number => "u128Number",
        Scalar::Int(IntType::U128) => "u128",
        Scalar::Int(IntType::Usize) => match holding {
            IntegerHolding::Exact => "usize",
            IntegerHolding::Bigint => "u64",
            IntegerHolding::Number => "u64Number",
        },
        Scalar::Int(IntType::Isize) => match holding {
            IntegerHolding::Exact => "isize",
            IntegerHolding::Bigint => "i64",
            IntegerHolding::Number => "i64Number",
        },
    }
}
