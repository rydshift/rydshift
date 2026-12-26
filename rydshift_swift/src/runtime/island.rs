//! What generated code names of the runtime's island declarations: the members of `Island`,
//! of a codec, a writer and a reader, and the codecs `IslandCodecs` gives.

use rydshift_ir::island::home::Scalar;

/// The label of each support entry `IslandEntries` is made of, and the name the island's support
/// exports it under (`rydshift_ir`'s `shim/entries.rs`). A native island's main thread is the
/// process's, so `end_main_thread` is none of them.
pub(crate) const ENTRY_LABELS: [(&str, &str); 25] = [
    ("outcome", "outcome"),
    ("message", "message"),
    ("messageLength", "message_length"),
    ("locationFile", "location_file"),
    ("locationFileLength", "location_file_length"),
    ("locationLine", "location_line"),
    ("locationColumn", "location_column"),
    ("programPanic", "program_panic"),
    ("input", "input"),
    ("output", "output"),
    ("outputLength", "output_length"),
    ("writeOut", "write_out"),
    ("flushOut", "flush_out"),
    ("nameThread", "name_thread"),
    ("callerSite", "caller_site"),
    ("errorFormat", "error_format"),
    ("errorSource", "error_source"),
    ("errorDescription", "error_description"),
    ("errorCause", "error_cause"),
    ("errorRelease", "error_release"),
    ("cellAct", "cell_act"),
    ("cellNews", "cell_news"),
    ("sharedHold", "shared_hold"),
    ("sharedCounts", "shared_counts"),
    ("sharedUpgrade", "shared_upgrade"),
];

/// A member of `Island`, of an `IslandCodec`, or of an `IslandWriter` or `IslandReader`.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum IslandMember {
    /// `Island.call`: a call whose values each cross as themselves.
    Call,
    /// `Island.tracked`: the call of a function that tracks its caller, at the program's call.
    Tracked,
    /// `Island.begin`: the writer of a call's arguments.
    Begin,
    /// `Island.beginPlacing`: one that writes text lent with where it lies.
    BeginPlacing,
    /// `Island.givingLentValues`: the writer begun, noting where it writes each shared reference
    /// whose place the program has, for the answer to give back the one it was lent.
    GivingLentValues,
    /// `Island.send`: a call whose values cross as bytes.
    Send,
    /// `Island.sendChanging`: one that writes back what it lent to be changed.
    SendChanging,
    /// Names a value lent to change whose changes go home once the values the call gives that
    /// borrow it are gone (`IslandExport::goes_home`).
    GoesHome,
    HomeNamed,
    ChangesGoHome,
    /// `IslandWriter.changes`: what the parameter just written lends to change inside it.
    Changes,
    /// `IslandWriter.lent`: the place of a parameter that is a mutable reference, recorded; and
    /// with no argument, the places the parameter just written lends to change.
    Lent,
    /// The end of the process, where an island breaks what it promises.
    Broken,
    /// `IslandChanges.read`: what reads that back.
    ReadChanges,
    /// `Island.release`: the drop of a value that stays in the island.
    Release,
    /// `Island.copy`: the copy of a value of a `Copy` type that stays in the island.
    Copy,
    /// `Island.lendSlice`: a `&[T]` lent as where its elements are, which the island shares.
    LendSlice,
    /// `Island.lendChars`: a `&[char]`, its elements as their scalar values.
    LendChars,
    /// `Island.lendText`: a `&str`, as where its bytes are.
    LendText,
    /// `Island.lendMutSlice`: a `&mut [T]`, which the island changes in place.
    LendMutSlice,
    /// `Island.lendMutChars`: a `&mut [char]`, the same.
    LendMutChars,
    /// `Island.formatter`: the codec of a formatter lent to the island.
    Formatter,
    LentFormatter,
    /// `Island.formatted`: what the island wrote to the formatter it was lent.
    Formatted,
    Encode,
    Decode,
    /// `IslandWriter.variant` and `IslandReader.variant`: the number of an enum's variant.
    Variant,
    /// `IslandReader.finish`: that the answer holds nothing more.
    Finish,
    /// `Island.kept`: the handle of a value of a `Copy` type, written with what holds it.
    Kept,
    /// `Island.proxies`: what a call of a generic export hands its proxies.
    Proxies,
    /// `Island.proxyMethods`: the program's implementation of each method they forward.
    ProxyMethods,
    /// `Island.proxySlot`: the holder of one slot's values.
    ProxySlot,
    /// `Island.proxyTypes`: the entry of each slot's implementations.
    ProxyTypes,
    /// `Island.proxyOwned`: a value of the program's the island then owns.
    ProxyOwned,
    /// `Island.proxyShared`: one lent to it for the call.
    ProxyShared,
    /// `Island.proxyMutable`: a mutable reference to one, lent for the call.
    ProxyMutable,
    /// `Island.proxyReferenced`: a reference a proxied method gives back, to the receiver or
    /// to a value lent for the call.
    ProxyReferenced,
    /// `Island.proxyReferencedMutable`: a mutable one, as `ProxyReferenced` is.
    ProxyReferencedMutable,
    /// An option of a reference a proxied method gives back: whether it holds one, then the
    /// reference.
    ProxyReferencedOptional,
    /// An option of a mutable reference, as `ProxyReferencedOptional` is.
    ProxyReferencedMutableOptional,
    /// `Island.proxyLeaving`: a proxied method's call, with what it leaves of each value the
    /// island lent it to change.
    ProxyLeaving,
    /// `Island.proxyMoved`: a value the island gives back.
    ProxyMoved,
    /// `Island.proxyRead`: a shared reference to a value the island holds.
    ProxyRead,
    /// `Island.proxyChanged`: a mutable reference to one.
    ProxyChanged,
    /// `Island.proxiesEnd`: the end of the call, which ends what the island borrowed.
    ProxiesEnd,
}

impl IslandMember {
    pub(crate) const fn as_str(self) -> &'static str {
        match self {
            IslandMember::Call => "call",
            IslandMember::Tracked => "tracked",
            IslandMember::Begin => "begin",
            IslandMember::BeginPlacing => "beginPlacing",
            IslandMember::GivingLentValues => "givingLentValues",
            IslandMember::Send => "send",
            IslandMember::SendChanging => "sendChanging",
            IslandMember::GoesHome => "goesHome",
            IslandMember::HomeNamed => "homeNamed",
            IslandMember::ChangesGoHome => "changesGoHome",
            IslandMember::Changes => "changes",
            IslandMember::Lent => "lent",
            IslandMember::Broken => "broken",
            IslandMember::ReadChanges => "read",
            IslandMember::Release => "release",
            IslandMember::Copy => "copy",
            IslandMember::LendSlice => "lendSlice",
            IslandMember::LendChars => "lendChars",
            IslandMember::LendText => "lendText",
            IslandMember::LendMutSlice => "lendMutSlice",
            IslandMember::LendMutChars => "lendMutChars",
            IslandMember::Formatter => "formatter",
            IslandMember::LentFormatter => "lentFormatter",
            IslandMember::Formatted => "formatted",
            IslandMember::Encode => "encode",
            IslandMember::Decode => "decode",
            IslandMember::Variant => "variant",
            IslandMember::Finish => "finish",
            IslandMember::Kept => "kept",
            IslandMember::Proxies => "proxies",
            IslandMember::ProxyMethods => "proxyMethods",
            IslandMember::ProxySlot => "proxySlot",
            IslandMember::ProxyTypes => "proxyTypes",
            IslandMember::ProxyOwned => "proxyOwned",
            IslandMember::ProxyShared => "proxyShared",
            IslandMember::ProxyMutable => "proxyMutable",
            IslandMember::ProxyReferenced => "proxyReferenced",
            IslandMember::ProxyReferencedMutable => "proxyReferencedMutable",
            IslandMember::ProxyReferencedOptional => "proxyReferencedOptional",
            IslandMember::ProxyReferencedMutableOptional => "proxyReferencedMutableOptional",
            IslandMember::ProxyLeaving => "proxyLeaving",
            IslandMember::ProxyMoved => "proxyMoved",
            IslandMember::ProxyRead => "proxyRead",
            IslandMember::ProxyChanged => "proxyChanged",
            IslandMember::ProxiesEnd => "proxiesEnd",
        }
    }
}

/// A codec of `IslandCodecs`: a value, or a function of the codecs of the parts.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Codec {
    Scalar(Scalar),
    Unit,
    /// `!`, which has no values to cross.
    Never,
    /// `PhantomData`, the runtime's, of no bytes.
    PhantomData,
    /// `&str`, the runtime's `Str`.
    Text,
    /// `String`, the runtime's `RustString`.
    String,
    FmtError,
    Vec,
    Slice,
    /// A shared slice the program holds where it lies, as a `MutSlice`.
    HeldSlice,
    /// A shared reference to a sized value the program holds where it lies, as a `MutRef`.
    HeldValue,
    /// `IslandCodecs.passed`: a shared reference held as its value, in an answer that says where
    /// each refers.
    Passed,
    /// `IslandCodecs.referred`: a shared reference to an object, which is that object.
    Referred,
    Array,
    Option,
    Result,
    Box,
    /// A tuple of one field, the runtime's `Tuple1`.
    Tuple1,
    /// A tuple of two fields or more.
    Tuple,
    /// A value that stays in the island, by its address.
    Handle,
    /// A slice of values that stay in the island, by where its elements are and how many.
    HandleElements,
    /// A value that stays in the island whose size only a pointer knows, by its address and the
    /// pointer's metadata.
    WideHandle,
    /// `BTreeMap`, of the codecs of its keys and values, how its keys compare and what drops them.
    BTreeMap,
    /// `BTreeSet`, of the codec of its elements, how they compare and what drops them.
    BTreeSet,
    /// `HashMap`, of the codecs of its keys, values and hasher, the group its table reads and how
    /// its keys hash and compare.
    HashMap,
    /// `HashSet`, of the codecs of its elements and hasher, the group its table reads and how its
    /// elements hash and compare.
    HashSet,
    /// `VecDeque`, of the codec of its elements.
    VecDeque,
    /// `LinkedList`, of the codec of its elements.
    LinkedList,
    /// `BinaryHeap`, of the codec of its elements and how they compare.
    BinaryHeap,
    /// `cmp::Reverse`, of the codec of what it holds.
    Reverse,
    /// `ops::Bound`, of the codec of its end.
    Bound,
    /// `task::Poll`, of the codec of what is ready.
    Poll,
    /// `RandomState`, its keys.
    RandomState,
    /// `&OsStr` or `&Path`, the runtime's vector of its bytes, as its bytes.
    OsBytes,
    /// `Cow`, of the codecs of what it borrows and what it owns.
    Cow,
    /// `io::Error`, of the island's entries, which reach a payload it keeps.
    IoError,
    /// `string::FromUtf8Error`, as its bytes.
    FromUtf8Error,
    /// A reference to an error trait object the island gives back, of its entries.
    ErrorObject,
    /// A trait object in an allocation the program shares with the island.
    Object,
    /// `Rc` or `Arc`, an allocation the program shares with the island, of its entries and the
    /// codec of its value.
    Shared,
    /// A weak reference to one, and a cell the program and the island both reach.
    Weak,
    Cell,
    RefCell,
    /// A `OnceCell` or a `OnceLock`, by the kind it is, a lock and an atomic, each one cell the
    /// program and the island reach by its number.
    Once,
    Mutex,
    RwLock,
    Atomic,
    /// What a shared reference lends the island for the call, of the codec of what it lends.
    Lending,
    /// A mutable reference inside another value: a `MutRef`, of the codec of what it refers to.
    Changing,
    /// One that is the object it refers to, of its codec and what makes it take another's contents.
    ChangingObject,
    /// One to a slice, the runtime's `MutSlice`, of the codec of the slice.
    ChangingSlice,
    /// One to a value that stays in the island, of the codec of its handle.
    ChangingHandle,
    /// The answer that is a mutable reference into what the call lent to change, of the places
    /// each parameter lent.
    Placed,
    /// `start..end` of integers or `char`s, the runtime's `RustRange`, of the codec of its ends.
    Range,
    /// `start..end` of anything else, the runtime's `ValueRange`, of the codec of its ends.
    ValueRange,
    /// `start..=end` of what the runtime steps, of the codec of its ends.
    RangeInclusive,
    /// `start..=end` of anything else, the runtime's `ValueRangeInclusive`.
    ValueRangeInclusive,
    /// `start..` of what the runtime steps, of the codec of its start and whether it checks
    /// overflow as it steps.
    RangeFrom,
    /// `start..` of anything else, the runtime's `ValueRangeFrom`.
    ValueRangeFrom,
    RangeTo,
    RangeToInclusive,
    RangeFull,
    /// `cmp::Ordering`.
    Ordering,
    /// `process::ExitCode`, as its status.
    ExitCode,
    /// `time::Duration`, as its seconds and its nanoseconds.
    Duration,
    /// `net`'s addresses, each as the integers it is made of.
    IpAddr,
    Ipv4Addr,
    Ipv6Addr,
    SocketAddr,
    SocketAddrV4,
    SocketAddrV6,
}

impl Codec {
    /// Its name: a scalar's is its type's as Rust names it.
    pub(crate) fn as_str(self) -> &'static str {
        match self {
            Codec::Scalar(scalar) => scalar.rust_name(),
            Codec::Unit => "unit",
            Codec::Never => "never",
            Codec::PhantomData => "phantomData",
            Codec::Text => "text",
            Codec::String => "string",
            Codec::FmtError => "fmtError",
            Codec::Vec => "vec",
            Codec::Slice => "slice",
            Codec::HeldSlice => "heldSlice",
            Codec::HeldValue => "heldValue",
            Codec::Passed => "passed",
            Codec::Referred => "referred",
            Codec::Array => "array",
            Codec::Option => "option",
            Codec::Result => "result",
            Codec::Box => "box",
            Codec::Tuple1 => "tuple1",
            Codec::Tuple => "tuple",
            Codec::Handle => "handle",
            Codec::HandleElements => "handleElements",
            Codec::WideHandle => "wideHandle",
            Codec::BTreeMap => "btreeMap",
            Codec::BTreeSet => "btreeSet",
            Codec::HashMap => "hashMap",
            Codec::HashSet => "hashSet",
            Codec::VecDeque => "vecDeque",
            Codec::LinkedList => "linkedList",
            Codec::BinaryHeap => "binaryHeap",
            Codec::Reverse => "reverse",
            Codec::Bound => "bound",
            Codec::Poll => "poll",
            Codec::RandomState => "randomState",
            Codec::OsBytes => "osBytes",
            Codec::Cow => "cow",
            Codec::IoError => "ioError",
            Codec::FromUtf8Error => "fromUtf8Error",
            Codec::ErrorObject => "errorObject",
            Codec::Object => "object",
            Codec::Shared => "shared",
            Codec::Weak => "weak",
            Codec::Cell => "cell",
            Codec::RefCell => "refCell",
            Codec::Once => "once",
            Codec::Mutex => "mutex",
            Codec::RwLock => "rwLock",
            Codec::Atomic => "atomic",
            Codec::Lending => "lending",
            Codec::Changing => "changing",
            Codec::ChangingObject => "changingObject",
            Codec::ChangingSlice => "changingSlice",
            Codec::Placed => "placed",
            Codec::ChangingHandle => "changingHandle",
            Codec::Range => "range",
            Codec::ValueRange => "valueRange",
            Codec::RangeInclusive => "rangeInclusive",
            Codec::ValueRangeInclusive => "valueRangeInclusive",
            Codec::RangeFrom => "rangeFrom",
            Codec::ValueRangeFrom => "valueRangeFrom",
            Codec::RangeTo => "rangeTo",
            Codec::RangeToInclusive => "rangeToInclusive",
            Codec::RangeFull => "rangeFull",
            Codec::Ordering => "ordering",
            Codec::ExitCode => "exitCode",
            Codec::Duration => "duration",
            Codec::IpAddr => "ipAddr",
            Codec::Ipv4Addr => "ipv4Addr",
            Codec::Ipv6Addr => "ipv6Addr",
            Codec::SocketAddr => "socketAddr",
            Codec::SocketAddrV4 => "socketAddrV4",
            Codec::SocketAddrV6 => "socketAddrV6",
        }
    }
}

/// The runtime's declarations for islands that generated code names.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum IslandType {
    Island,
    /// Where the parts of what a call lends lie, and of one type.
    LentLayouts,
    LentLayout,
    LentRow,
    Codec,
    Codecs,
    Entries,
    /// How the keys of a hash map that crosses hash and compare.
    Hashing,
    /// How the keys of an ordered collection that crosses compare.
    Ordering,
    /// How the elements of a heap that crosses compare.
    Heaping,
    /// The codec of a `BuildHasherDefault`, of the type of its hashers.
    DefaultedHashers,
    Handle,
    /// A slice of values that stay in an island, by where its elements are and how many.
    Elements,
    /// A value that stays in an island whose size only a pointer knows, by its address and the
    /// pointer's metadata.
    WideHandle,
    Kept,
    /// What a type whose values stay in an island conforms to, which a pointer to one reads the
    /// island's address of.
    Placed,
    /// A place lent to change, and how a codec finds the parts of what it crosses.
    Place,
    Parts,
    /// What makes an error object whose value crosses to an island as itself.
    Payloads,
    Reader,
    Writer,
    /// What one call of the program's implementation by a proxy reads and writes.
    ProxyCall,
    /// The program's implementation of one method a proxy forwards.
    ProxyMethod,
    /// The holder of the values of one slot of a generic export.
    ProxySlot,
    /// Buffers of vectored io the island lends the program to read into.
    LentIoSlices,
    LentWhere,
}

impl IslandType {
    pub(crate) const fn as_str(self) -> &'static str {
        match self {
            IslandType::Island => "Island",
            IslandType::Codec => "IslandCodec",
            IslandType::Codecs => "IslandCodecs",
            IslandType::Entries => "IslandEntries",
            IslandType::Hashing => "IslandHashing",
            IslandType::Ordering => "IslandOrdering",
            IslandType::Heaping => "IslandHeaping",
            IslandType::DefaultedHashers => "IslandDefaultedHashers",
            IslandType::Handle => "IslandHandle",
            IslandType::Elements => "IslandElements",
            IslandType::WideHandle => "IslandWideHandle",
            IslandType::Kept => "IslandKept",
            IslandType::Placed => "IslandPlaced",
            IslandType::Place => "IslandPlace",
            IslandType::Parts => "IslandParts",
            IslandType::LentLayouts => "IslandLentLayouts",
            IslandType::LentLayout => "IslandLentLayout",
            IslandType::LentRow => "IslandLentRow",
            IslandType::Payloads => "IslandPayloads",
            IslandType::Reader => "IslandReader",
            IslandType::Writer => "IslandWriter",
            IslandType::ProxyCall => "ProxyCall",
            IslandType::ProxyMethod => "ProxyMethod",
            IslandType::ProxySlot => "ProxySlot",
            IslandType::LentIoSlices => "LentIoSlices",
            IslandType::LentWhere => "IslandLentWhere",
        }
    }
}
