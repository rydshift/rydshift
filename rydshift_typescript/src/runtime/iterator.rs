//! Runtime iterator static members and record fields.

use rydshift_ir::call::TraitId;
use rydshift_ir::std_item::StdTrait;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum IteratorMethod {
    FromRecord,
    /// `fromRecord` of a record whose `usize`s use the exact hybrid representation.
    FromRecordHybrid,
    /// `fromRecord` of a record whose `usize`s are bigints.
    FromRecordWide,
    /// The record of `impl Iterator for Box<I>`, made of `I`'s.
    BoxedRecord,
    /// The record of `dyn Iterator`, which steps what the object holds through its vtable.
    ObjectRecord,
    /// What a trait object reaches through its vtable of the records of its value's impls.
    ObjectMembers,
    /// The record of `impl Iterator for &mut I`, made of `I`'s.
    MutRefRecord,
    /// An iterator record called through what holds its iterator: a `RefMut`, or the place of a
    /// borrow of a borrow.
    BorrowedRecord,
    /// A record whose items are made what code that names their type holds.
    TurnedRecord,
    /// A double-ended iterator record called through a `RefMut`.
    BorrowedDoubleEndedRecord,
    /// An exact-size iterator record called through a `RefMut`.
    BorrowedExactSizeRecord,
    /// A box of an iterator, which forwards what Rust's `impl Iterator for Box<I>` forwards.
    Boxed,
    /// A collection as the iterator that owns it, which drops what it does not give.
    Owned,
    /// The elements a vector's `IntoIter` or `Drain`, or a slice's `Iter`, has not given yet:
    /// their `AsRef<[T]>`.
    AsSlice,
    /// The elements a slice's `IterMut` has not given places of yet: its `AsRef<[T]>`.
    AsPlacesSlice,
}

impl IteratorMethod {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::FromRecord => "fromRecord",
            Self::FromRecordHybrid => "fromRecordHybrid",
            Self::FromRecordWide => "fromRecordWide",
            Self::BoxedRecord => "boxedRecord",
            Self::ObjectRecord => "objectRecord",
            Self::ObjectMembers => "objectMembers",
            Self::MutRefRecord => "mutRefRecord",
            Self::TurnedRecord => "turnedRecord",
            Self::BorrowedRecord => "borrowedRecord",
            Self::BorrowedDoubleEndedRecord => "borrowedDoubleEndedRecord",
            Self::BorrowedExactSizeRecord => "borrowedExactSizeRecord",
            Self::Boxed => "boxed",
            Self::Owned => "from",
            Self::AsSlice => "asSlice",
            Self::AsPlacesSlice => "asPlacesSlice",
        }
    }

    /// The function that makes of a record of `trait_id` one called with what holds its iterator as
    /// `v`: a guard, or the place of a borrow.
    pub fn of_held(trait_id: TraitId) -> Option<Self> {
        [
            (StdTrait::Iterator, Self::BorrowedRecord),
            (
                StdTrait::DoubleEndedIterator,
                Self::BorrowedDoubleEndedRecord,
            ),
            (StdTrait::ExactSizeIterator, Self::BorrowedExactSizeRecord),
        ]
        .into_iter()
        .find(|(candidate, _)| trait_id == TraitId::Std(*candidate))
        .map(|(_, method)| method)
    }

    /// The function that makes an iterator of a record, as the crate holds a `usize`.
    pub const fn from_record(holding: crate::decisions::IntegerHolding) -> Self {
        match holding {
            crate::decisions::IntegerHolding::Exact => Self::FromRecordHybrid,
            crate::decisions::IntegerHolding::Number => Self::FromRecord,
            crate::decisions::IntegerHolding::Bigint => Self::FromRecordWide,
        }
    }
}

/// What the runtime's fuse does with an iterator once it ends.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum FuseEnd {
    /// Drops it, as `Fuse` drops one that is not `FusedIterator`.
    Drops,
    /// Keeps it and asks it again.
    Keeps,
}

impl FuseEnd {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Drops => "drops",
            Self::Keeps => "keeps",
        }
    }
}

/// How the standard library may read an iterator by position, where it may: the runtime's
/// `Access`, whose default is not at all.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Access {
    /// Where it is not coerced: what an owning iterator of `Copy` items gives up.
    Positional,
    /// Wherever: what a slice's iterator lends.
    Coercible,
}

impl Access {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Positional => "positional",
            Self::Coercible => "coercible",
        }
    }
}

/// What each item a flattening flattens holds: the runtime's `Holds`, by its `kind`.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum HoldsKind {
    Fixed,
    AtMostOne,
}

impl HoldsKind {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Fixed => "fixed",
            Self::AtMostOne => "atMostOne",
        }
    }
}

/// The fields of the runtime's `Holds`.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum HoldsField {
    Kind,
    Size,
}

impl HoldsField {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Kind => "kind",
            Self::Size => "size",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum IteratorRecordMethod {
    Next,
    SizeHint,
    NextBack,
    Len,
}

impl IteratorRecordMethod {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Next => "next",
            Self::SizeHint => "sizeHint",
            Self::NextBack => "nextBack",
            Self::Len => "len",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum IterMethod {
    OnceWith,
    RepeatWith,
    RepeatN,
    Enumerate,
    /// `enumerate` for a crate whose `usize` is a bigint.
    EnumerateWide,
    Filter,
    Map,
    MapTracked,
    Sum,
    SumOptions,
    SumResults,
    Rev,
    CollectVec,
    CollectOptionVec,
    CollectResultVec,
    CollectString,
    CollectOptionString,
    CollectResultString,
    CollectUnit,
    CollectOptionUnit,
    CollectResultUnit,
    CollectTokenTrees,
    CollectTokenStreams,
    CollectOptionHashMap,
    CollectOptionHashSet,
    CollectOptionBTreeMap,
    CollectOptionBTreeSet,
    CollectOptionVecDeque,
    CollectOptionLinkedList,
    CollectOptionBinaryHeap,
    CollectResultHashMap,
    CollectResultHashSet,
    CollectResultBTreeMap,
    CollectResultBTreeSet,
    CollectResultVecDeque,
    CollectResultLinkedList,
    CollectResultBinaryHeap,
    Count,
    Eq,
    Find,
    Copied,
    CollectHashMap,
    CollectHashSet,
    CollectBTreeMap,
    CollectBTreeSet,
    CollectVecDeque,
    CollectLinkedList,
    CollectBinaryHeap,
    CollectTuple,
    PartitionInto,
    All,
    Inspect,
    Take,
    FilterMap,
    Zip,
    Chain,
    Skip,
    TakeWhile,
    SkipWhile,
    StepBy,
    Peekable,
    Peek,
    PeekMut,
    Next,
    FlatMap,
    Flatten,
    FlattenInto,
    FlatMapInto,
    Scan,
    ScanRef,
    Fold,
    TryFoldOption,
    TryFoldResult,
    TryRfoldOption,
    TryRfoldResult,
    TryFindOption,
    TryFindResult,
    TryReduceOption,
    TryReduceResult,
    Product,
    ProductOptions,
    ProductResults,
    Min,
    Max,
    MinByKey,
    MaxBy,
    Position,
    Any,
    Last,
    Nth,
    Len,
    IsEmpty,
    Unzip,
    Partition,
    PartitionInPlace,
    IsPartitioned,
    ExtendTuple,
    ExtendOne,
    ExtendReserve,
    ExtendUnit,
    Cloned,
    MapWhile,
    Fuse,
    FuseFused,
    ByRef,
    Reduce,
    FindMap,
    Rposition,
    MinBy,
    MaxByKey,
    ForEach,
    SizeHint,
    NextBack,
    NthBack,
    Rfind,
    Rfold,
    Once,
    Empty,
    FromFn,
    Successors,
    Repeat,
    Cycle,
    NextIf,
    NextIfEq,
    TryForEachOption,
    TryForEachResult,
    Ne,
    Cmp,
    PartialCmp,
    PartialLt,
    PartialLe,
    PartialGt,
    PartialGe,
    IsSorted,
    IsSortedBy,
    IsSortedByKey,
}

impl IterMethod {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::RepeatN => "repeatN",
            Self::Enumerate => "enumerate",
            Self::EnumerateWide => "enumerateWide",
            Self::Filter => "filter",
            Self::Map => "map",
            Self::MapTracked => "mapTracked",
            Self::Sum => "sum",
            Self::SumOptions => "sumOptions",
            Self::SumResults => "sumResults",
            Self::Rev => "rev",
            Self::CollectVec => "collectVec",
            Self::CollectOptionVec => "collectOptionVec",
            Self::CollectResultVec => "collectResultVec",
            Self::CollectString => "collectString",
            Self::CollectOptionString => "collectOptionString",
            Self::CollectResultString => "collectResultString",
            Self::CollectUnit => "collectUnit",
            Self::CollectOptionUnit => "collectOptionUnit",
            Self::CollectResultUnit => "collectResultUnit",
            Self::CollectTokenTrees => "collectTokenTrees",
            Self::CollectTokenStreams => "collectTokenStreams",
            Self::CollectOptionHashMap => "collectOptionHashMap",
            Self::CollectOptionHashSet => "collectOptionHashSet",
            Self::CollectOptionBTreeMap => "collectOptionBTreeMap",
            Self::CollectOptionBTreeSet => "collectOptionBTreeSet",
            Self::CollectOptionVecDeque => "collectOptionVecDeque",
            Self::CollectOptionLinkedList => "collectOptionLinkedList",
            Self::CollectOptionBinaryHeap => "collectOptionBinaryHeap",
            Self::CollectResultHashMap => "collectResultHashMap",
            Self::CollectResultHashSet => "collectResultHashSet",
            Self::CollectResultBTreeMap => "collectResultBTreeMap",
            Self::CollectResultBTreeSet => "collectResultBTreeSet",
            Self::CollectResultVecDeque => "collectResultVecDeque",
            Self::CollectResultLinkedList => "collectResultLinkedList",
            Self::CollectResultBinaryHeap => "collectResultBinaryHeap",
            Self::Count => "count",
            Self::Eq => "eq",
            Self::Find => "find",
            Self::Copied => "copied",
            Self::CollectHashMap => "collectHashMap",
            Self::CollectHashSet => "collectHashSet",
            Self::CollectBTreeMap => "collectBTreeMap",
            Self::CollectBTreeSet => "collectBTreeSet",
            Self::CollectVecDeque => "collectVecDeque",
            Self::CollectLinkedList => "collectLinkedList",
            Self::CollectBinaryHeap => "collectBinaryHeap",
            Self::CollectTuple => "collectTuple",
            Self::PartitionInto => "partitionInto",
            Self::All => "all",
            Self::Inspect => "inspect",
            Self::Take => "take",
            Self::FilterMap => "filterMap",
            Self::Zip => "zip",
            Self::Chain => "chain",
            Self::Skip => "skip",
            Self::TakeWhile => "takeWhile",
            Self::SkipWhile => "skipWhile",
            Self::StepBy => "stepBy",
            Self::Peekable => "peekable",
            Self::Peek => "peek",
            Self::PeekMut => "peekMut",
            Self::Next => "next",
            Self::FlatMap => "flatMap",
            Self::Flatten => "flatten",
            Self::FlattenInto => "flattenInto",
            Self::FlatMapInto => "flatMapInto",
            Self::Scan => "scan",
            Self::ScanRef => "scanRef",
            Self::Fold => "fold",
            Self::TryFoldOption => "tryFoldOption",
            Self::TryFoldResult => "tryFoldResult",
            Self::TryRfoldOption => "tryRfoldOption",
            Self::TryRfoldResult => "tryRfoldResult",
            Self::TryFindOption => "tryFindOption",
            Self::TryFindResult => "tryFindResult",
            Self::TryReduceOption => "tryReduceOption",
            Self::TryReduceResult => "tryReduceResult",
            Self::Product => "product",
            Self::ProductOptions => "productOptions",
            Self::ProductResults => "productResults",
            Self::Min => "min",
            Self::Max => "max",
            Self::MinByKey => "minByKey",
            Self::MaxBy => "maxBy",
            Self::Position => "position",
            Self::Any => "any",
            Self::Last => "last",
            Self::Nth => "nth",
            Self::Len => "len",
            Self::IsEmpty => "isEmpty",
            Self::Unzip => "unzip",
            Self::Partition => "partition",
            Self::PartitionInPlace => "partitionInPlace",
            Self::IsPartitioned => "isPartitioned",
            Self::ExtendTuple => "extendTuple",
            Self::ExtendOne => "extendOne",
            Self::ExtendReserve => "extendReserve",
            Self::ExtendUnit => "extendUnit",
            Self::Cloned => "cloned",
            Self::MapWhile => "mapWhile",
            Self::Fuse => "fuse",
            Self::FuseFused => "fuseFused",
            Self::ByRef => "byRef",
            Self::Reduce => "reduce",
            Self::FindMap => "findMap",
            Self::Rposition => "rposition",
            Self::MinBy => "minBy",
            Self::MaxByKey => "maxByKey",
            Self::ForEach => "forEach",
            Self::SizeHint => "sizeHint",
            Self::NextBack => "nextBack",
            Self::NthBack => "nthBack",
            Self::Rfind => "rfind",
            Self::Rfold => "rfold",
            Self::Once => "once",
            Self::Empty => "empty",
            Self::FromFn => "fromFn",
            Self::OnceWith => "onceWith",
            Self::RepeatWith => "repeatWith",
            Self::Successors => "successors",
            Self::Repeat => "repeat",
            Self::Cycle => "cycle",
            Self::NextIf => "nextIf",
            Self::NextIfEq => "nextIfEq",
            Self::TryForEachOption => "tryForEachOption",
            Self::TryForEachResult => "tryForEachResult",
            Self::Ne => "ne",
            Self::Cmp => "cmp",
            Self::PartialCmp => "partialCmp",
            Self::PartialLt => "partialLt",
            Self::PartialLe => "partialLe",
            Self::PartialGt => "partialGt",
            Self::PartialGe => "partialGe",
            Self::IsSorted => "isSorted",
            Self::IsSortedBy => "isSortedBy",
            Self::IsSortedByKey => "isSortedByKey",
        }
    }
}

/// A field of the operations `Iter.sum` and `Iter.product` are handed: what an integer's or a
/// float's namespace has, or what generated code puts together in its place.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum NumericOpsField {
    SumIdentity,
    ProductIdentity,
    Add,
    Mul,
}

impl NumericOpsField {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::SumIdentity => "sumIdentity",
            Self::ProductIdentity => "productIdentity",
            Self::Add => "add",
            Self::Mul => "mul",
        }
    }
}
