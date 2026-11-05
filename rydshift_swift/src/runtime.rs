//! What generated code names of the `RydshiftMirror` runtime.

pub(crate) mod island;
mod names;

use crate::swift::{Argument, Expression, Literal, Thrown, Throws, Type};

/// The Swift module of the runtime.
pub(crate) const MODULE: &str = "RydshiftMirror";

/// A declaration of the runtime that generated code names.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Runtime {
    Argument,
    Arguments,
    Arrays,
    BinaryHeap,
    PeekMut,
    Boolean,
    Borrowed,
    Bounds,
    BuildHasherDefault,
    BuildHasherWitness,
    Box,
    BTreeEntry,
    BTreeMap,
    BTreeSet,
    Char,
    Cmp,
    CharIndices,
    CharTryFromError,
    Chars,
    CloneWitness,
    Copied,
    CopyWitness,
    DebugWitness,
    DefaultHasher,
    DefaultWitness,
    DisplayWitness,
    OctalWitness,
    LowerHexWitness,
    UpperHexWitness,
    BinaryWitness,
    LowerExpWitness,
    UpperExpWitness,
    Discriminant,
    DynDebug,
    Elements,
    EntryDrops,
    Floating,
    HashWitness,
    HasherWitness,
    FmtError,
    FmtResult,
    Formatter,
    Holds,
    FromFn,
    FromUtf8Error,
    HashEntry,
    HashMap,
    HashSet,
    Instant,
    Integer,
    /// The operators of `num::Wrapping` of an integer, which Swift holds as the integer.
    Wrapping,
    /// The operators of `num::Saturating` of an integer.
    Saturating,
    Io,
    Iter,
    IteratorWitness,
    IteratorImplWitness,
    IteratedGlue,
    IntoIteratedGlue,
    ChainIter,
    CycleIter,
    EnumerateIter,
    FilterIter,
    FilterMapIter,
    FlattenIter,
    FuseIter,
    InspectIter,
    IterClone,
    MapIter,
    MapWhileIter,
    Repeat,
    RepeatN,
    RevIter,
    Referred,
    Reverse,
    SkipIter,
    SkipWhileIter,
    StepByIter,
    TakeIter,
    TakeWhileIter,
    ZipIter,
    Live,
    MutRef,
    MutableReference,
    MutSlice,
    Memory,
    Mutex,
    MutexGuard,
    OnMainActor,
    Option,
    OrdWitness,
    Ordered,
    Ordering,
    OverflowChecks,
    Owning,
    Panic,
    Panics,
    ParseBoolError,
    ParseCharError,
    ParseFloatError,
    ParseIntError,
    PartialEqWitness,
    PartialOrdWitness,
    Peekable,
    Piece,
    Place,
    Placeholder,
    Primitive,
    RandomState,
    RustRange,
    RustRangeFrom,
    RustRangeFull,
    RustRangeInclusive,
    RustRangeTo,
    RustRangeToInclusive,
    RustDuration,
    RustResult,
    Future,
    Poll,
    Resumption,
    StepEnd,
    FutureWitness,
    Polled,
    Context,
    Waker,
    RustString,
    SharedReference,
    Slices,
    SortLayout,
    Sorts,
    Stepped,
    Str,
    Successors,
    SystemTime,
    SystemTimeError,
    TableGroup,
    TableItems,
    Tuple1,
    TupleClone,
    TupleCopy,
    TupleDefault,
    TupleDebug,
    TupleHash,
    TupleOrd,
    TuplePartialEq,
    TuplePartialOrd,
    TryFromIntError,
    Unit,
    Utf8Error,
    ValueRange,
    ValueRangeFrom,
    ValueRangeInclusive,
    Vec,
    VecDeque,
    Windows,
    Chunks,
    Cell,
    Rc,
    Ref,
    RefCell,
    RefMut,
    Weak,
    PoisonError,
    RwLock,
    RwLockReadGuard,
    RwLockWriteGuard,
    TryLockError,
    Bound,
    Cow,
    OwnedClone,
    OwnedSlice,
    PhantomData,
    TypeName,
    DebugStruct,
    DebugTuple,
    DebugList,
    DebugMap,
    AsMutThrough,
    AsMutWitness,
    AsRefWitness,
    BackIteratingAs,
    BorrowMutWitness,
    BorrowWitness,
    BorrowedThrough,
    CharFromByte,
    DerefWitness,
    DoubleEndedIteratorWitness,
    FloatFromFloat,
    FloatFromInteger,
    FloatSum,
    FromIteratorWitness,
    FromStrWitness,
    FromWitness,
    IntegerFrom,
    IntegerFromBool,
    IntegerFromChar,
    IntegerSum,
    IntoByFrom,
    IntoIteratorWitness,
    IntoWitness,
    Itself,
    Iterable,
    IteratingAs,
    IteratingThrough,
    LentHeld,
    LentPlace,
    LentThrough,
    NumberProduct,
    ProductWitness,
    Reflexive,
    SteppedBack,
    SteppedOwning,
    StringFromStr,
    SumWitness,
    Fresh,
    DynAuto,
    DynDisplay,
    DynError,
    TryFromWitness,
    TryIntoWitness,
    TryFromByInto,
    TryIntoByTryFrom,
    IntegerTryFrom,
    CharTryFrom,
    ToStringWitness,
    Displayed,
    ToOwnedWitness,
    IndexWitness,
    IndexMutWitness,
    DerefMutWitness,
    ExactSizeIteratorWitness,
    ExactIteratingAs,
    SteppedExact,
    ExtendWitness,
    RangeBoundsWitness,
    PairRangeBounds,
    ErrorWitness,
    Sourceless,
    AnyWitness,
    AssertUnwindSafe,
    Identified,
    TypeId,
    ExitCode,
    Alignment,
    ManuallyDrop,
    DynAny,
    RangeView,
    ScanIter,
    SteppedClone,
    TypeLayoutKind,
    RustLayout,
    LayoutNiche,
    LayoutRepr,
    LayoutInteger,
    TableItemsKind,
    DropGlue,
    NoGlue,
    StrSplit,
    SplitWhitespace,
    OwningClone,
    ConstValue,
    GluedIterable,
    Process,
    StdLocations,
    Location,
    Island,
    IslandCodec,
    IslandCodecs,
    IslandEntries,
    IslandHandle,
    IslandReader,
    IslandWriter,
    Threads,
    JoinHandle,
    ScopedJoinHandle,
    ThreadScope,
    ThreadBuilder,
    RustThread,
    ThreadId,
    LocalKey,
    PanicHookInfo,
    Condvar,
    WaitTimeoutResult,
    Barrier,
    BarrierWaitResult,
    Sender,
    SyncSender,
    Receiver,
    SendError,
    TrySendError,
    RecvError,
    TryRecvError,
    RecvTimeoutError,
    RustAtomic,
    RustAtomicValue,
    AtomicOrdering,
    IoError,
    AccessError,
}

impl Runtime {
    /// The declaration as a value: `RydshiftMirror.Io`.
    pub(crate) fn value(self) -> Expression {
        Expression::path(MODULE, &[self.as_str()])
    }

    /// The declaration as a type, with `arguments`.
    pub(crate) fn ty(self, arguments: Vec<Type>) -> Type {
        Type::Named {
            path: vec![MODULE.to_owned(), self.as_str().to_owned()],
            arguments,
        }
    }
}

/// What every function and closure of generated code throws: a panic.
pub(crate) fn panic_type() -> Type {
    Runtime::Panic.ty(Vec::new())
}

/// What a function or a closure that may panic throws.
pub(crate) fn panics() -> Throws {
    Throws {
        ty: panic_type(),
        thrown: Thrown::Panic,
    }
}

/// What a function or a closure that reads a resumption throws: the cancellation of the future
/// whose body it steps, as well as a panic.
pub(crate) fn cancels() -> Throws {
    Throws {
        ty: panic_type(),
        thrown: Thrown::Cancellation,
    }
}

/// `function`, which owns nothing, as the runtime's `Owning` of a `dyn Fn…`, with nothing to drop.
pub(crate) fn owning_of(function: Expression) -> Expression {
    Runtime::Owning.value().call_with(vec![
        Argument {
            label: None,
            value: function,
        },
        Argument {
            label: Some("drop".to_owned()),
            value: Expression::Literal(Literal::Nil),
        },
    ])
}

#[cfg(test)]
mod tests {
    use rydshift_ir::std_item::StdType;
    use rydshift_ir::types::Type;

    /// The runtime tells a panic's `&str` and `String` payloads apart by the identities the back
    /// end gives those types, the IR's text of each, which it writes out.
    #[test]
    fn the_runtime_names_the_payload_types_as_the_back_end_does() {
        let panics = include_str!("../../mirror/swift/Sources/RydshiftMirror/lang/Panic.swift");
        let literal = Type::Reference {
            mutable: false,
            pointee: Box::new(Type::Str),
        };
        let formatted = Type::Std(StdType::String, Vec::new());
        for payload in [literal, formatted] {
            let identity = format!("TypeId(Str(\"{payload:?}\"))");
            assert!(
                panics.contains(&identity),
                "{identity} is not in Panic.swift"
            );
        }
    }
}
