//! Runtime iterator static members and record fields.

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum IteratorMethod {
    FromRecord,
}

impl IteratorMethod {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::FromRecord => "fromRecord",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum IteratorRecordMethod {
    Next,
}

impl IteratorRecordMethod {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Next => "next",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum IterMethod {
    RepeatN,
    Enumerate,
    Filter,
    Map,
    Sum,
    SumOptions,
    SumResults,
    Rev,
    CollectVec,
    CollectOptionVec,
    CollectResultVec,
    CollectString,
    Count,
    Eq,
    Find,
    Copied,
    CollectHashMap,
    CollectHashSet,
    CollectBTreeMap,
    CollectBTreeSet,
    CollectVecDeque,
    CollectBinaryHeap,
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
    Next,
    FlatMap,
    Flatten,
    FlattenInto,
    FlatMapInto,
    Scan,
    Fold,
    TryFoldOption,
    TryFoldResult,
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
    Unzip,
    Partition,
    Cloned,
    MapWhile,
    Fuse,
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
}

impl IterMethod {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::RepeatN => "repeatN",
            Self::Enumerate => "enumerate",
            Self::Filter => "filter",
            Self::Map => "map",
            Self::Sum => "sum",
            Self::SumOptions => "sumOptions",
            Self::SumResults => "sumResults",
            Self::Rev => "rev",
            Self::CollectVec => "collectVec",
            Self::CollectOptionVec => "collectOptionVec",
            Self::CollectResultVec => "collectResultVec",
            Self::CollectString => "collectString",
            Self::Count => "count",
            Self::Eq => "eq",
            Self::Find => "find",
            Self::Copied => "copied",
            Self::CollectHashMap => "collectHashMap",
            Self::CollectHashSet => "collectHashSet",
            Self::CollectBTreeMap => "collectBTreeMap",
            Self::CollectBTreeSet => "collectBTreeSet",
            Self::CollectVecDeque => "collectVecDeque",
            Self::CollectBinaryHeap => "collectBinaryHeap",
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
            Self::Next => "next",
            Self::FlatMap => "flatMap",
            Self::Flatten => "flatten",
            Self::FlattenInto => "flattenInto",
            Self::FlatMapInto => "flatMapInto",
            Self::Scan => "scan",
            Self::Fold => "fold",
            Self::TryFoldOption => "tryFoldOption",
            Self::TryFoldResult => "tryFoldResult",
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
            Self::Unzip => "unzip",
            Self::Partition => "partition",
            Self::Cloned => "cloned",
            Self::MapWhile => "mapWhile",
            Self::Fuse => "fuse",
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
