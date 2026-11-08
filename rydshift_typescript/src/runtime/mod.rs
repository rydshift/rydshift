//! The names of `@rydshift/mirror`, the runtime library generated TypeScript imports.

pub mod atomic;
pub mod methods;
mod names;
mod scalars;
mod values;

pub mod cells;
pub mod clones;
pub mod dynamic;

/// The module specifier generated code imports the runtime from.
pub const RUNTIME_MODULE: &str = "@rydshift/mirror";

use names::runtime_names;

runtime_names! {
    /// A value the runtime exports: a namespace of functions, or a function.
    RuntimeValue {
        I8 => "I8",
        I16 => "I16",
        I32 => "I32",
        I64 => "I64",
        I64Number => "I64Number",
        I128 => "I128",
        I128Number => "I128Number",
        Isize => "Isize",
        IsizeWide => "IsizeWide",
        U8 => "U8",
        U16 => "U16",
        U32 => "U32",
        U64 => "U64",
        U64Number => "U64Number",
        U128 => "U128",
        U128Number => "U128Number",
        Usize => "Usize",
        UsizeWide => "UsizeWide",
        IntegerCrossing => "IntegerCrossing",
        F32 => "F32",
        F64 => "F64",
        Bool => "Bool",
        Atomic => "Atomic",
        AtomicOrdering => "AtomicOrdering",
        Char => "Char",
        Ascii => "Ascii",
        Str => "Str",
        RustString => "RustString",
        Fmt => "Fmt",
        Formatter => "Formatter",
        DebugStruct => "DebugStruct",
        DebugTuple => "DebugTuple",
        DebugList => "DebugList",
        DebugMap => "DebugMap",
        Dyn => "Dyn",
        Destructor => "Destructor",
        Closure => "Closure",
        Format => "format",
        Print => "print",
        Eprint => "eprint",
        Io => "Io",
        IoError => "IoError",
        Process => "Process",
        Thread => "Thread",
        LocalKey => "LocalKey",
        Island => "Island",
        Kernels => "Kernels",
        ToLowercase => "ToLowercase",
        ToUppercase => "ToUppercase",
        Vec => "Vec",
        Mem => "Mem",
        Cmp => "Cmp",
        Some => "some",
        Ok => "ok",
        Err => "err",
        UnwrapSome => "unwrapSome",
        PanicArguments => "panicArguments",
        LiteralPayload => "LITERAL",
        PanicLiteral => "panicLiteral",
        PanicFormatted => "panicFormatted",
        Unwinding => "unwinding",
        AbortOnPanic => "abortOnPanic",
        AbortImmediatelyOnPanic => "abortImmediatelyOnPanic",
        MeasureInUtf16 => "measureInUtf16",
        Continued => "continued",
        ContinueUnwinding => "continueUnwinding",
        Option => "Option",
        Result => "Result",
        Tuple => "Tuple",
        Unit => "Unit",
        RangeInclusive => "RangeInclusive",
        Range => "Range",
        RangeFrom => "RangeFrom",
        Ref => "ref",
        FieldRef => "fieldRef",
        RefRecord => "RefRecord",
        Deref => "deref",
        AssignThrough => "assignThrough",
        AssignInPlace => "assignInPlace",
        AsRef => "asRef",
        Rc => "Rc",
        Weak => "Weak",
        Cell => "Cell",
        RefCell => "RefCell",
        BorrowRef => "BorrowRef",
        BorrowRefMut => "BorrowRefMut",
        BorrowError => "BorrowError",
        BorrowMutError => "BorrowMutError",
        Mutex => "Mutex",
        MutexGuard => "MutexGuard",
        RwLock => "RwLock",
        RwLockReadGuard => "RwLockReadGuard",
        RwLockWriteGuard => "RwLockWriteGuard",
        Instant => "Instant",
        SystemTime => "SystemTime",
        SystemTimeError => "SystemTimeError",
        PoisonError => "PoisonError",
        TryLockError => "TryLockError",
        Duration => "Duration",
        ParseIntError => "ParseIntError",
        Utf8Error => "Utf8Error",
        FromUtf8Error => "FromUtf8Error",
        ParseFloatError => "ParseFloatError",
        ParseBoolError => "ParseBoolError",
        AccessError => "AccessError",
        ParseCharError => "ParseCharError",
        Never => "Never",
        TypeId => "TypeId",
        TryFromIntError => "TryFromIntError",
        CharTryFromError => "CharTryFromError",
        Ordering => "Ordering",
        RangeFull => "RangeFull",
        FmtError => "FmtError",
        Discriminant => "Discriminant",
        HashMap => "HashMap",
        HashSet => "HashSet",
        BTreeMap => "BTreeMap",
        BTreeSet => "BTreeSet",
        VecDeque => "VecDeque",
        BinaryHeap => "BinaryHeap",
        PeekMut => "PeekMut",
        Reverse => "Reverse",
        AssertUnwindSafe => "AssertUnwindSafe",
        Unwind => "Unwind",
        ManuallyDrop => "ManuallyDrop",
        ExitCode => "ExitCode",
        RangeTo => "RangeTo",
        RangeToInclusive => "RangeToInclusive",
        Iter => "Iter",
        IterDebug => "IterDebug",
        Layouts => "Layouts",
        Location => "Location",
        Future => "Future",
        Waker => "Waker",
        Context => "Context",
        Poll => "Poll",
        Bound => "Bound",
        Cow => "Cow",
        Hasher => "Hasher",
        DefaultHasher => "DefaultHasher",
        RandomState => "RandomState",
        BuildHasherDefault => "BuildHasherDefault",
        Browser => "Browser",
        HostGlobal => "host",
    }
}

runtime_names! {
    /// A type the runtime exports.
    RuntimeType {
        Dyn => "Dyn",
        ErrorVtable => "ErrorVtable",
        ErrorKind => "ErrorKind",
        IoError => "IoError",
        Option => "Option",
        Result => "Result",
        Arguments => "Arguments",
        Argument => "Argument",
        Iter => "Iter",
        RangeInclusive => "RangeInclusive",
        Range => "Range",
        RangeFrom => "RangeFrom",
        Ref => "Ref",
        Rc => "Rc",
        Weak => "Weak",
        Cell => "Cell",
        RefCell => "RefCell",
        BorrowRef => "BorrowRef",
        BorrowRefMut => "BorrowRefMut",
        BorrowError => "BorrowError",
        BorrowMutError => "BorrowMutError",
        Mutex => "Mutex",
        MutexGuard => "MutexGuard",
        RwLock => "RwLock",
        RwLockReadGuard => "RwLockReadGuard",
        RwLockWriteGuard => "RwLockWriteGuard",
        LocalKey => "LocalKey",
        PoisonError => "PoisonError",
        TryLockError => "TryLockError",
        Instant => "Instant",
        SystemTime => "SystemTime",
        SystemTimeError => "SystemTimeError",
        ParseIntError => "ParseIntError",
        Utf8Error => "Utf8Error",
        FromUtf8Error => "FromUtf8Error",
        TryFromIntError => "TryFromIntError",
        CharTryFromError => "CharTryFromError",
        Duration => "Duration",
        ParseFloatError => "ParseFloatError",
        ParseBoolError => "ParseBoolError",
        AccessError => "AccessError",
        ParseCharError => "ParseCharError",
        Formatter => "Formatter",
        DebugStruct => "DebugStruct",
        DebugTuple => "DebugTuple",
        DebugList => "DebugList",
        DebugMap => "DebugMap",
        Ordering => "OrderingType",
        Alignment => "Alignment",
        RangeFull => "RangeFull",
        SliceMut => "SliceMut",
        FmtError => "FmtError",
        Discriminant => "DiscriminantObject",
        HashMap => "HashMap",
        HashSet => "HashSet",
        BTreeMap => "BTreeMap",
        BTreeSet => "BTreeSet",
        VecDeque => "VecDeque",
        BinaryHeap => "BinaryHeap",
        PeekMut => "PeekMut",
        RustString => "RustString",
        Reverse => "Reverse",
        AssertUnwindSafe => "AssertUnwindSafe",
        Entry => "Entry",
        BTreeEntry => "BTreeEntry",
        RangeTo => "RangeTo",
        RangeToInclusive => "RangeToInclusive",
        Hasher => "Hasher",
        HasherRecord => "HasherRecord",
        WriteRecord => "WriteRecord",
        DefaultHasher => "DefaultHasher",
        RandomState => "RandomState",
        BuildHasherDefault => "BuildHasherDefault",
        BuildHasher => "BuildHasher",
        Peekable => "Peekable",
        Future => "Future",
        Context => "Context",
        Waker => "Waker",
        Poll => "Poll",
        Bound => "Bound",
        Cow => "Cow",
        Atomic => "AtomicType",
        AtomicOrdering => "AtomicOrderingType",
        RangeBounds => "RangeBounds",
        RangeBoundsRecord => "RangeBoundsRecord",
        Handle => "Handle",
        Host => "Host",
        HostFunction => "HostFunction",
        PromiseFuture => "PromiseFuture",
        SpawnedWorker => "SpawnedWorker",
        WorkerScope => "WorkerScope",
        ToLowercase => "ToLowercase",
        ToUppercase => "ToUppercase",
        SortLayout => "SortLayout",
        ArrayIter => "ArrayIter",
        UncountedIter => "UncountedIter",
        HashDrain => "HashDrain",
        TextIter => "TextIter",
        SpliceIter => "SpliceIter",
        FromFnIter => "FromFnIter",
        RepeatIter => "RepeatIter",
        RepeatNIter => "RepeatNIter",
        SuccessorsIter => "SuccessorsIter",
        MapIter => "MapIter",
        FilterIter => "FilterIter",
        FilterMapIter => "FilterMapIter",
        EnumerateIter => "EnumerateIter",
        ZipIter => "ZipIter",
        ChainIter => "ChainIter",
        TakeIter => "TakeIter",
        SkipIter => "SkipIter",
        TakeWhileIter => "TakeWhileIter",
        SkipWhileIter => "SkipWhileIter",
        MapWhileIter => "MapWhileIter",
        StepByIter => "StepByIter",
        RevIter => "RevIter",
        FlatMapIter => "FlatMapIter",
        FlattenIter => "FlattenIter",
        ScanIter => "ScanIter",
        InspectIter => "InspectIter",
        FuseIter => "FuseIter",
        CycleIter => "CycleIter",
        BTreeSetDifference => "BTreeSetDifference",
        BTreeSetIntersection => "BTreeSetIntersection",
        BTreeSetUnion => "BTreeSetUnion",
        BTreeSetSymmetricDifference => "BTreeSetSymmetricDifference",
        Remade => "Remade",
        Glue => "Glue",
        Location => "Location",
        PanicHookInfo => "PanicHookInfo",
        PanicHook => "PanicHook",
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum FutureMethod {
    FromCoroutine,
    Ready,
    Record,
    Noop,
    FromWaker,
    Waker,
    Wake,
    /// What drives a future to the promise a JavaScript caller gets.
    Promise,
    /// The caller's location of a `#[track_caller]` async body: the poll's resuming it.
    Caller,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum DurationMethod {
    FromSecs,
    FromMillis,
    AsSecs,
    SubsecMillis,
    AsMillis,
    Sum,
    /// A sum of options of durations, which ends at the first `None`.
    SumSome,
    /// A sum of results of durations, which ends at the first `Err`.
    SumOk,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum RangeMethod {
    New,
    Chars,
    Bounds,
    ContainsWith,
    IsEmptyWith,
    Start,
    End,
    IntoInner,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum CharMethod {
    ToU32,
    IsAlphabetic,
    IsNumeric,
    IsAlphanumeric,
    IsWhitespace,
    IsUppercase,
    IsLowercase,
    IsAsciiDigit,
    IsAsciiAlphabetic,
    IsAsciiUppercase,
    IsAsciiLowercase,
    EqIgnoreAsciiCase,
    ToLowercase,
    ToUppercase,
    IsAsciiPunctuation,
    ToDigit,
    FromDigit,
    LenUtf8,
    FromU8,
    TryFromU32,
}

pub mod collection;
pub mod collection_method;
pub mod crossing;
pub mod fmt;
pub mod format_spec;
pub mod integer;
pub mod island;
pub mod iterator;
pub mod javascript;
pub mod kernels;
pub mod library;
pub mod locals;
pub mod option_result;
pub mod ordering;
pub mod poll;
pub mod process;
pub mod records;
pub mod vec;

/// A function of the `Str` namespace.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum StrMethod {
    Contains,
    Reserve,
    /// The forms of a `String` held as an object (`RustString`), which keeps its capacity.
    ReserveExact,
    ShrinkToFit,
    ShrinkTo,
    Capacity,
    New,
    /// A `&mut str` of a `String` held as an object: its writes are the string's.
    LentStr,
    /// A `String` made from text, with room for exactly it.
    From,
    /// A `String` made from a `char`.
    FromChar,
    /// The byte vector a `String` hands its buffer to.
    IntoBytes,
    /// Text with each of an iterable's items appended.
    Extend,
    /// `String == str` and `str == String`, of a `String` held as an object.
    PartialEqStr,
    StrPartialEq,
    /// A `Display` record without the `to_string` the standard library specializes its type's
    /// by: a reference's, which writes through `Display`.
    Unspecialized,
    Trim,
    IsEmpty,
    StartsWith,
    Len,
    ToUppercase,
    StripPrefix,
    Push,
    Chars,
    PushStr,
    Insert,
    CharIndices,
    /// `char_indices` for a crate whose `usize` is a bigint.
    CharIndicesWide,
    Bytes,
    GetRange,
    Find,
    Rfind,
    Split,
    SplitWhitespace,
    Lines,
    TrimStart,
    TrimEnd,
    TrimMatches,
    StripSuffix,
    Replace,
    ToLowercase,
    EndsWith,
    Repeat,
    SplitOnce,
    AsBytes,
    ToAsciiUppercase,
    ToAsciiLowercase,
    EqIgnoreAsciiCase,
    SliceRange,
    SliceRangeMut,
    Truncate,
    Clear,
    InsertStr,
    Retain,
    Remove,
    Pop,
    SplitOff,
    DrainIterRange,
    TrimStartMatches,
    TrimEndMatches,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum MemMethod {
    Swap,
    SwapObjects,
    Replace,
    ReplaceObject,
    ReplaceArray,
    /// The forms for a reference to a type parameter, which is a `Ref` or an object in place.
    SwapThrough,
    ReplaceThrough,
}

/// A function of a floating-point namespace.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum FloatMethod {
    FromStr,
    /// An integer held as a `bigint` cast to the float.
    FromBigInt,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum TupleMethod {
    Copy,
}
