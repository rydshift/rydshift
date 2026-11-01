//! The names of `@rydshift/mirror`, the runtime library generated TypeScript imports.

pub mod methods;
mod scalars;
mod values;

pub mod cells;
pub mod clones;
pub mod dynamic;

/// The module specifier generated code imports the runtime from.
pub const RUNTIME_MODULE: &str = "@rydshift/mirror";

/// An enum of runtime names: its variants in order, the name each is exported under, and all
/// of them as a list.
macro_rules! runtime_names {
    ($(#[$meta:meta])* $name:ident { $($variant:ident => $text:literal,)+ }) => {
        $(#[$meta])*
        #[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
        pub enum $name {
            $($variant,)+
        }

        impl $name {
            pub const ALL: &'static [Self] = &[$(Self::$variant,)+];

            pub const fn as_str(self) -> &'static str {
                match self {
                    $(Self::$variant => $text,)+
                }
            }
        }
    };
}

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
        Char => "Char",
        Ascii => "Ascii",
        Str => "Str",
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
        Panic => "panic",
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
        Reverse => "Reverse",
        ManuallyDrop => "ManuallyDrop",
        ExitCode => "ExitCode",
        RangeTo => "RangeTo",
        RangeToInclusive => "RangeToInclusive",
        Iter => "Iter",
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
        HashMap => "HashMap",
        HashSet => "HashSet",
        BTreeMap => "BTreeMap",
        BTreeSet => "BTreeSet",
        VecDeque => "VecDeque",
        BinaryHeap => "BinaryHeap",
        Reverse => "Reverse",
        Entry => "Entry",
        BTreeEntry => "BTreeEntry",
        RangeTo => "RangeTo",
        RangeToInclusive => "RangeToInclusive",
        Hasher => "Hasher",
        HasherRecord => "HasherRecord",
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
pub enum OptionResultMethod {
    Unwrap,
    Expect,
    UnwrapErr,
    UnwrapOr,
    IsSome,
    IsNone,
    IsOk,
    IsErr,
    Map,
    MapErr,
    AndThen,
    OrElse,
    Or,
    Filter,
    UnwrapOrElse,
    OkOr,
    OkOrElse,
    Take,
    Replace,
    AsRef,
    AsMut,
    AsDeref,
    GetOrInsertWith,
    Zip,
    Xor,
    Flatten,
    IsSomeAnd,
    IsNoneOr,
    MapOr,
    MapOrElse,
    Ok,
    Err,
    Copied,
    Cloned,
    Iter,
    Insert,
    GetOrInsert,
    GetOrInsertDefault,
    IterMut,
    IntoIter,
    TakeIf,
    Unzip,
    ExpectErr,
    UnwrapUnchecked,
    ExpectUnchecked,
    UnwrapErrUnchecked,
    ExpectErrUnchecked,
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
pub mod ordering;
pub mod poll;
pub mod process;
pub mod records;
pub mod vec;

/// A function of the `Str` namespace.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum StrMethod {
    Contains,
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
