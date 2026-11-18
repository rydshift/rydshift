//! Where Rust's default of a provided method calls another, which an impl's own of that one
//! reports where it tracks its caller.

use super::ProvidedMethod;
use crate::std_sites::IteratorsSite;

impl ProvidedMethod {
    /// The site in the standard library where this method's default calls `reached`, one of
    /// those `calls` names: what an impl's own `reached` that tracks its caller reports.
    pub fn reached_at(self, reached: ProvidedMethod) -> Option<IteratorsSite> {
        let (called, site) = match self {
            ProvidedMethod::Nth => (
                ProvidedMethod::AdvanceBy,
                IteratorsSite::IteratorNthAdvanceBy,
            ),
            ProvidedMethod::NthBack => (
                ProvidedMethod::AdvanceBackBy,
                IteratorsSite::IteratorNthBackAdvanceBackBy,
            ),
            ProvidedMethod::Ne => (ProvidedMethod::Eq, IteratorsSite::IteratorNeEq),
            ProvidedMethod::Eq => (ProvidedMethod::EqBy, IteratorsSite::IteratorEqEqBy),
            ProvidedMethod::Lt => (
                ProvidedMethod::PartialCmp,
                IteratorsSite::IteratorLtPartialCmp,
            ),
            ProvidedMethod::Le => (
                ProvidedMethod::PartialCmp,
                IteratorsSite::IteratorLePartialCmp,
            ),
            ProvidedMethod::Gt => (
                ProvidedMethod::PartialCmp,
                IteratorsSite::IteratorGtPartialCmp,
            ),
            ProvidedMethod::Ge => (
                ProvidedMethod::PartialCmp,
                IteratorsSite::IteratorGePartialCmp,
            ),
            ProvidedMethod::PartialCmp => (
                ProvidedMethod::PartialCmpBy,
                IteratorsSite::IteratorPartialCmpPartialCmpBy,
            ),
            ProvidedMethod::Cmp => (ProvidedMethod::CmpBy, IteratorsSite::IteratorCmpCmpBy),
            ProvidedMethod::IsSorted => (
                ProvidedMethod::IsSortedBy,
                IteratorsSite::IteratorIsSortedIsSortedBy,
            ),
            ProvidedMethod::MaxByKey => (ProvidedMethod::Map, IteratorsSite::IteratorMaxByKeyMap),
            ProvidedMethod::MinByKey => (ProvidedMethod::Map, IteratorsSite::IteratorMinByKeyMap),
            ProvidedMethod::IsSortedByKey => {
                (ProvidedMethod::Map, IteratorsSite::IteratorIsSortedByKeyMap)
            }
            ProvidedMethod::SizeHint
            | ProvidedMethod::Count
            | ProvidedMethod::Last
            | ProvidedMethod::AdvanceBy
            | ProvidedMethod::StepBy
            | ProvidedMethod::Chain
            | ProvidedMethod::Zip
            | ProvidedMethod::Intersperse
            | ProvidedMethod::IntersperseWith
            | ProvidedMethod::Map
            | ProvidedMethod::ForEach
            | ProvidedMethod::Filter
            | ProvidedMethod::FilterMap
            | ProvidedMethod::Enumerate
            | ProvidedMethod::Peekable
            | ProvidedMethod::SkipWhile
            | ProvidedMethod::TakeWhile
            | ProvidedMethod::MapWhile
            | ProvidedMethod::Skip
            | ProvidedMethod::Take
            | ProvidedMethod::Scan
            | ProvidedMethod::FlatMap
            | ProvidedMethod::Flatten
            | ProvidedMethod::Fuse
            | ProvidedMethod::Inspect
            | ProvidedMethod::ByRef
            | ProvidedMethod::Collect
            | ProvidedMethod::TryCollect
            | ProvidedMethod::CollectInto
            | ProvidedMethod::Partition
            | ProvidedMethod::PartitionInPlace
            | ProvidedMethod::IsPartitioned
            | ProvidedMethod::TryFold
            | ProvidedMethod::TryForEach
            | ProvidedMethod::Fold
            | ProvidedMethod::Reduce
            | ProvidedMethod::TryReduce
            | ProvidedMethod::All
            | ProvidedMethod::Any
            | ProvidedMethod::Find
            | ProvidedMethod::FindMap
            | ProvidedMethod::TryFind
            | ProvidedMethod::Position
            | ProvidedMethod::Rposition
            | ProvidedMethod::Max
            | ProvidedMethod::Min
            | ProvidedMethod::MaxBy
            | ProvidedMethod::MinBy
            | ProvidedMethod::Rev
            | ProvidedMethod::Unzip
            | ProvidedMethod::Copied
            | ProvidedMethod::Cloned
            | ProvidedMethod::Cycle
            | ProvidedMethod::ArrayChunks
            | ProvidedMethod::Sum
            | ProvidedMethod::Product
            | ProvidedMethod::CmpBy
            | ProvidedMethod::PartialCmpBy
            | ProvidedMethod::EqBy
            | ProvidedMethod::IsSortedBy
            | ProvidedMethod::AdvanceBackBy
            | ProvidedMethod::TryRfold
            | ProvidedMethod::Rfold
            | ProvidedMethod::Rfind
            | ProvidedMethod::Len
            | ProvidedMethod::IsEmpty => return None,
        };
        (called == reached).then_some(site)
    }
}
