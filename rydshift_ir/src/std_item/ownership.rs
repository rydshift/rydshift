//! What each standard function can drop of the values it is given or holds. Most keep every one:
//! they store it, return it, or hand it to a closure. The others drop one inside the library,
//! where a back end has to run its drop glue.

use super::c_str::CStrFunction;
use super::cell::CellFunction;
use super::clone::CloneFunction;
use super::cmp::CmpFunction;
use super::collection::{CollectionFunction, CollectionKind};
use super::item::StdItem;
use super::iter::IterFunction;
use super::option_result::OptionResultFunction;
use super::sync::SyncFunction;
use super::vec::VecFunction;

/// What a standard function can drop inside the library.
#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
#[cfg_attr(not(feature = "exhaustive"), non_exhaustive)]
pub enum Drops {
    Nothing,
    /// Any value it is given or holds.
    Anything,
    /// Only the argument at this position.
    Argument(usize),
    /// Only this part of its receiver: the payload of an `Option`, the value (0) or the error
    /// (1) of a `Result`.
    ReceiverPart(usize),
    /// Only items of the iterator it is called on.
    Items,
}

impl Drops {
    fn unless(keeps_values: bool) -> Self {
        if keeps_values {
            Self::Nothing
        } else {
            Self::Anything
        }
    }
}

impl StdItem {
    /// What the function can drop of the values it is given or holds.
    pub fn drops(self) -> Drops {
        match self {
            Self::Cell(function) => Drops::unless(function.keeps_values()),
            Self::Once(function) => Drops::unless(function.keeps_values()),
            Self::Cmp(function) => Drops::unless(function.keeps_values()),
            Self::Collection(function) => Drops::unless(function.keeps_values()),
            Self::Iter(function) => function.drops(),
            Self::OptionResult(function) => function.drops(),
            Self::Vec(function) => Drops::unless(function.keeps_values()),
            Self::Library(function) => Drops::unless(function.keeps_values()),
            Self::CollectionMethod(call) => Drops::unless(call.keeps_values()),
            Self::Thread(function) => Drops::unless(function.keeps_values()),
            // The receiver a channel is made with drops the messages it still holds as it goes.
            Self::Sync(SyncFunction::Channel | SyncFunction::SyncChannel) => Drops::Anything,
            // A closure a complete `Once` has no use for is dropped uncalled.
            Self::SyncOnce(function) => Drops::unless(!function.takes_closure()),
            Self::Unwind(function) => Drops::unless(function.keeps_values()),
            // A function handed a value it views as text by `AsRef` owns it, and drops it.
            Self::Path(function) => Drops::unless(!function.takes_viewed_value()),
            Self::Env(function) => Drops::unless(!function.takes_values()),
            // `CString::new` makes a vector of what it takes, which it gives back in its error.
            Self::CStr(function) => Drops::unless(function != CStrFunction::CStringNew),
            Self::Fs(function) => Drops::unless(function.viewed().is_empty() && !function.views_after_receiver()),
            Self::Process(function) => Drops::unless(!function.takes_values()),
            // The target drops what it held.
            Self::Clone(CloneFunction::CloneFrom) => Drops::Anything,
            // These work on references, on values without drop glue, or move what they take.
            Self::Any(_)
            | Self::Char(_)
            | Self::Clone(CloneFunction::Clone | CloneFunction::Default)
            | Self::Duration(_)
            | Self::Fmt(_)
            | Self::Future(_)
            | Self::Hint(_)
            | Self::Io(_)
            | Self::Layout(_)
            | Self::Mem(_)
            | Self::Net(_)
            | Self::Num(_)
            | Self::Ops(_)
            | Self::Panic(_)
            // What a function of `proc_macro` is handed, an empty stream at most, has no glue.
            | Self::ProcMacro(_)
            | Self::Range(_)
            | Self::Slice(_)
            // A split moves its predicate into the iterator it makes, which drops it.
            | Self::SliceRuns(_)
            | Self::String(_)
            | Self::Sync(
                SyncFunction::CondvarNew
                | SyncFunction::CondvarWait
                | SyncFunction::CondvarWaitWhile
                | SyncFunction::CondvarWaitTimeout
                | SyncFunction::CondvarWaitTimeoutMs
                | SyncFunction::CondvarWaitTimeoutWhile
                | SyncFunction::CondvarNotifyOne
                | SyncFunction::CondvarNotifyAll
                | SyncFunction::WaitTimeoutResultTimedOut
                | SyncFunction::BarrierNew
                | SyncFunction::BarrierWait
                | SyncFunction::BarrierWaitResultIsLeader
                | SyncFunction::SenderSend
                | SyncFunction::SyncSenderSend
                | SyncFunction::SyncSenderTrySend
                | SyncFunction::ReceiverRecv
                | SyncFunction::ReceiverTryRecv
                | SyncFunction::ReceiverRecvTimeout
                | SyncFunction::ReceiverIter
                | SyncFunction::ReceiverTryIter,
            )
            | Self::Atomic(_) => Drops::Nothing,
        }
    }
}

impl CellFunction {
    fn keeps_values(self) -> bool {
        match self {
            // `set` drops the value the cell held.
            Self::CellSet => false,
            Self::RcNew
            | Self::RcDeref
            | Self::RcStrongCount
            | Self::RcWeakCount
            | Self::RcDowngrade
            | Self::RcPtrEq
            | Self::WeakNew
            | Self::WeakUpgrade
            | Self::CellNew
            | Self::CellGet
            | Self::RefCellNew
            | Self::RefCellBorrow
            | Self::RefCellBorrowMut
            | Self::RefCellIntoInner
            | Self::RefCellReplace
            | Self::RcGetMut
            | Self::RcMakeMut
            | Self::RcIntoInner
            | Self::CellTake
            | Self::RefCellReplaceWith
            | Self::RefCellTake
            | Self::RefMutMap
            | Self::CellGetMut
            | Self::CellFromMut
            | Self::MutexGetMut
            | Self::RwLockGetMut
            | Self::RefDeref
            | Self::RefMutDeref => true,
        }
    }
}

impl CmpFunction {
    fn keeps_values(self) -> bool {
        match self {
            // The one that is not returned is dropped.
            Self::Max | Self::Min | Self::MinMethod | Self::MaxMethod | Self::Clamp => false,
            Self::PartialLt
            | Self::PartialLe
            | Self::PartialGt
            | Self::PartialGe
            | Self::PartialCmp
            | Self::PartialEq
            | Self::PartialNe
            | Self::AssertReceiverIsTotalEq
            | Self::OrdCmp
            | Self::OrderingThen
            | Self::OrderingThenWith
            | Self::OrderingReverse
            | Self::OrderingIsLt
            | Self::OrderingIsLe
            | Self::OrderingIsGt
            | Self::OrderingIsGe
            | Self::OrderingIsEq
            | Self::OrderingIsNe
            | Self::DiscriminantValue => true,
        }
    }
}

/// Whether a collection keeps one entry per key, and so drops what a second one brings.
fn keyed(kind: CollectionKind) -> bool {
    match kind {
        CollectionKind::HashMap
        | CollectionKind::HashSet
        | CollectionKind::BTreeMap
        | CollectionKind::BTreeSet => true,
        CollectionKind::VecDeque | CollectionKind::BinaryHeap | CollectionKind::LinkedList => false,
    }
}

impl CollectionFunction {
    fn keeps_values(self) -> bool {
        match self {
            // A keyed collection drops the key or the element a later one replaces, and a heap
            // what it holds when a comparison panics while it is built.
            Self::From(kind) => !keyed(kind) && kind != CollectionKind::BinaryHeap,
            // The value is dropped when the entry is occupied.
            Self::OrInsert(_) => false,
            // The iterator drops the entries that are left when it is dropped.
            Self::IntoIter(_) => false,
            // A second entry for a key is dropped.
            Self::Collect(
                CollectionKind::HashMap
                | CollectionKind::HashSet
                | CollectionKind::BTreeMap
                | CollectionKind::BTreeSet,
            ) => false,
            // What a deque, a heap or a list gathered is dropped when the iterator panics.
            Self::Collect(
                CollectionKind::BinaryHeap | CollectionKind::VecDeque | CollectionKind::LinkedList,
            ) => false,
            // What was gathered is dropped when an item stops the collection.
            Self::CollectOption(_) | Self::CollectResult(_) => false,
            // `insert_entry` drops the value the entry held.
            Self::InsertEntry(_) => false,
            Self::AndModify(_)
            | Self::OrDefault(_)
            | Self::OrInsertWith(_)
            | Self::OrInsertWithKey(_)
            | Self::EntryKey(_)
            | Self::OccupiedGet(_)
            | Self::OccupiedGetMut(_)
            | Self::OccupiedInsert(_)
            | Self::OccupiedRemove(_)
            | Self::OccupiedRemoveEntry(_)
            | Self::VacantIntoKey(_)
            | Self::Index(_)
            | Self::ReverseNew
            | Self::WrappingNew
            | Self::SaturatingNew
            | Self::AssertUnwindSafeNew
            | Self::PeekMutPop
            | Self::PeekMutRefresh => true,
        }
    }
}

impl IterFunction {
    fn drops(self) -> Drops {
        match self {
            // These consume items without handing them on: they skip some, keep one of
            // several, or count them.
            Self::Filter
            | Self::Count
            | Self::Find
            | Self::TryFind
            | Self::TryFindOption
            | Self::TryFindResult
            | Self::Skip
            | Self::TakeWhile
            | Self::SkipWhile
            | Self::StepBy
            | Self::Min
            | Self::Max
            | Self::MinBy
            | Self::MinByKey
            | Self::MaxBy
            | Self::MaxByKey
            | Self::Last
            | Self::Nth
            | Self::NthBack
            | Self::Rfind
            // A sum or a comparison consumes its items, and a collection into an `Option` or
            // a `Result` drops what it gathered when it stops early.
            | Self::Sum
            | Self::Product
            | Self::Eq
            | Self::Ne
            | Self::Cmp
            | Self::PartialCmp
            | Self::Lt
            | Self::Le
            | Self::Gt
            | Self::Ge
            | Self::IsSorted
            | Self::IsSortedBy
            | Self::IsPartitioned
            // What it gathered is dropped when the iterator panics.
            | Self::CollectVec
            | Self::CollectOptionVec
            | Self::CollectResultVec => Drops::Items,
            // The value it repeats is dropped when fewer copies are taken than asked for.
            Self::RepeatN | Self::Repeat => Drops::Anything,
            // An item goes to a closure, into the result, or stays in the iterator.
            Self::IntoIter
            | Self::Enumerate
            | Self::Map
            | Self::Rev
            | Self::CollectString
            | Self::CollectOptionString
            | Self::CollectResultString
            | Self::CollectUnit
            | Self::CollectOptionUnit
            | Self::CollectResultUnit
            | Self::CollectTokenTrees
            | Self::CollectTokenStreams
            | Self::Copied
            | Self::Cloned
            | Self::All
            | Self::Inspect
            | Self::Take
            | Self::FilterMap
            | Self::Zip
            | Self::Chain
            | Self::Peekable
            | Self::Peek
            | Self::PeekMut
            | Self::Next
            | Self::NextBack
            | Self::FlatMap
            | Self::Flatten
            | Self::FlatMapFused
            | Self::FlattenFused
            | Self::Scan
            | Self::Fold
            | Self::Rfold
            // Its key function takes each item; the keys it makes are dropped with the glue it is handed.
            | Self::IsSortedByKey
            | Self::Reduce
            | Self::TryFold
            | Self::TryFoldOption
            | Self::TryFoldResult
            | Self::TryRfold
            | Self::TryRfoldOption
            | Self::TryRfoldResult
            | Self::TryReduce
            | Self::TryReduceOption
            | Self::TryReduceResult
            | Self::Position
            | Self::Rposition
            | Self::Any
            | Self::FindMap
            | Self::MapWhile
            | Self::Fuse
            | Self::FuseFused
            | Self::ByRef
            | Self::ForEach
            | Self::SizeHint
            | Self::Len
            | Self::IsEmpty
            | Self::Unzip
            | Self::Partition
            | Self::PartitionInPlace
            | Self::Once
            | Self::OnceWith
            | Self::RepeatWith
            | Self::Empty
            | Self::FromFn
            | Self::Successors
            | Self::Cycle
            | Self::NextIf
            | Self::NextIfEq
            | Self::TryForEach
            | Self::TryForEachOption
            | Self::TryForEachResult => Drops::Nothing,
        }
    }
}

impl OptionResultFunction {
    fn drops(self) -> Drops {
        match self {
            Self::TryFromOutput
            |
            // A fallback that is not needed.
            Self::BoolThenSome
            | Self::OptionOr
            | Self::OptionUnwrapOr
            | Self::OptionOkOr
            | Self::OptionMapOr
            | Self::OptionGetOrInsert => Drops::Argument(1),
            // A payload that is filtered out or replaced.
            Self::OptionFilter | Self::OptionInsert => Drops::ReceiverPart(0),
            // The error, when it panics or is discarded.
            Self::ResultUnwrap
            | Self::ResultExpect
            | Self::ResultOk
            | Self::ResultUnwrapOrDefault => Drops::ReceiverPart(1),
            // The value, when it panics or is discarded.
            Self::ResultUnwrapErr | Self::ResultExpectErr | Self::ResultErr => {
                Drops::ReceiverPart(0)
            }
            // Either side: the one that has no partner, the error or the fallback.
            Self::OptionZip | Self::OptionXor | Self::ResultUnwrapOr => Drops::Anything,
            // The payload the loop does not reach, and a result's error.
            Self::OptionIntoIter => Drops::ReceiverPart(0),
            Self::ResultIntoIter => Drops::Anything,
            Self::BoolThen
            | Self::OptionUnwrap
            | Self::OptionExpect
            | Self::OptionIsSome
            | Self::OptionIsNone
            | Self::OptionMap
            | Self::OptionAndThen
            | Self::OptionOrElse
            | Self::OptionUnwrapOrElse
            | Self::OptionUnwrapOrDefault
            | Self::OptionOkOrElse
            | Self::OptionTake
            | Self::OptionReplace
            | Self::OptionAsRef
            | Self::OptionAsMut
            | Self::OptionAsDeref
            | Self::OptionAsDerefMut
            | Self::OptionGetOrInsertWith
            | Self::OptionFlatten
            | Self::OptionIsSomeAnd
            | Self::OptionIsNoneOr
            | Self::OptionMapOrElse
            | Self::OptionCopied
            | Self::OptionCloned
            | Self::OptionIter
            | Self::ResultIsOk
            | Self::ResultIsErr
            | Self::ResultMapErr
            | Self::ResultMap
            | Self::ResultAndThen
            | Self::ResultOrElse
            | Self::ResultAsMut
            | Self::OptionGetOrInsertDefault
            | Self::OptionIterMut
            | Self::OptionTakeIf
            | Self::OptionUnzip
            | Self::ResultIterMut
            | Self::ResultCloned
            | Self::TryBranch
            | Self::TryFromResidual => Drops::Nothing,
        }
    }
}

impl VecFunction {
    fn keeps_values(self) -> bool {
        match self {
            // These drop elements, or leave them to an iterator's drop. `vec![value; 0]` drops
            // its value.
            Self::IntoIter
            | Self::Clear
            | Self::Dedup
            | Self::DedupByKey
            | Self::Retain
            | Self::Truncate
            | Self::Drain
            | Self::ExtractIf
            | Self::Splice
            | Self::FromElem
            | Self::Resize
            | Self::ResizeWith
            | Self::RetainMut
            | Self::DedupBy => false,
            Self::New
            | Self::WithCapacity
            | Self::BoxIntoVec
            | Self::Push
            | Self::WriteBoxViaMove
            | Self::BoxNewUninit
            | Self::BoxNew
            | Self::BoxLeak
            | Self::Len
            | Self::Iter
            | Self::Pop
            | Self::First
            | Self::IsEmpty
            | Self::ToVec
            | Self::AsSlice
            | Self::IntoBoxedSlice
            | Self::Insert
            | Self::Remove
            | Self::SwapRemove
            | Self::Extend
            | Self::ExtendOne
            | Self::ExtendReserve
            | Self::ExtendFromSlice
            | Self::SplitOff
            | Self::IntoVec
            | Self::Capacity
            | Self::Reserve
            | Self::ReserveExact
            | Self::TryReserve
            | Self::TryReserveExact
            | Self::ShrinkToFit
            | Self::ShrinkTo
            | Self::SpareCapacityMut
            | Self::SetLen => true,
        }
    }
}
