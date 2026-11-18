//! Where Rust's default of a provided method calls another, which an impl's own of that one
//! reports where it tracks its caller.

use super::ProvidedMethod;
use crate::std_sites::IteratorsSite;

impl ProvidedMethod {
    /// The site in the standard library where this method's default calls `reached`, one of
    /// those `calls` names: what an impl's own `reached` that tracks its caller reports.
    pub fn reached_at(self, reached: ProvidedMethod) -> Option<IteratorsSite> {
        let sites: &[(ProvidedMethod, IteratorsSite)] = match self {
            ProvidedMethod::Nth => &[(
                ProvidedMethod::AdvanceBy,
                IteratorsSite::IteratorNthAdvanceBy,
            )],
            ProvidedMethod::NthBack => &[(
                ProvidedMethod::AdvanceBackBy,
                IteratorsSite::IteratorNthBackAdvanceBackBy,
            )],
            ProvidedMethod::Ne => &[(ProvidedMethod::Eq, IteratorsSite::IteratorNeEq)],
            ProvidedMethod::Eq => &[(ProvidedMethod::EqBy, IteratorsSite::IteratorEqEqBy)],
            ProvidedMethod::Lt => &[(
                ProvidedMethod::PartialCmp,
                IteratorsSite::IteratorLtPartialCmp,
            )],
            ProvidedMethod::Le => &[(
                ProvidedMethod::PartialCmp,
                IteratorsSite::IteratorLePartialCmp,
            )],
            ProvidedMethod::Gt => &[(
                ProvidedMethod::PartialCmp,
                IteratorsSite::IteratorGtPartialCmp,
            )],
            ProvidedMethod::Ge => &[(
                ProvidedMethod::PartialCmp,
                IteratorsSite::IteratorGePartialCmp,
            )],
            ProvidedMethod::PartialCmp => &[(
                ProvidedMethod::PartialCmpBy,
                IteratorsSite::IteratorPartialCmpPartialCmpBy,
            )],
            ProvidedMethod::Cmp => &[(ProvidedMethod::CmpBy, IteratorsSite::IteratorCmpCmpBy)],
            ProvidedMethod::IsSorted => &[(
                ProvidedMethod::IsSortedBy,
                IteratorsSite::IteratorIsSortedIsSortedBy,
            )],
            ProvidedMethod::MaxByKey => {
                &[(ProvidedMethod::Map, IteratorsSite::IteratorMaxByKeyMap)]
            }
            ProvidedMethod::MinByKey => {
                &[(ProvidedMethod::Map, IteratorsSite::IteratorMinByKeyMap)]
            }
            ProvidedMethod::IsSortedByKey => {
                &[(ProvidedMethod::Map, IteratorsSite::IteratorIsSortedByKeyMap)]
            }
            ProvidedMethod::Count => &[(ProvidedMethod::Fold, IteratorsSite::IteratorCountFold)],
            ProvidedMethod::Last => &[(ProvidedMethod::Fold, IteratorsSite::IteratorLastFold)],
            ProvidedMethod::ForEach => {
                &[(ProvidedMethod::Fold, IteratorsSite::IteratorForEachFold)]
            }
            ProvidedMethod::Partition => {
                &[(ProvidedMethod::Fold, IteratorsSite::IteratorPartitionFold)]
            }
            ProvidedMethod::Reduce => &[(ProvidedMethod::Fold, IteratorsSite::IteratorReduceFold)],
            ProvidedMethod::AdvanceBy => &[(
                ProvidedMethod::TryFold,
                IteratorsSite::IteratorAdvanceByTryFold,
            )],
            ProvidedMethod::TryForEach => &[(
                ProvidedMethod::TryFold,
                IteratorsSite::IteratorTryForEachTryFold,
            )],
            ProvidedMethod::TryReduce => &[(
                ProvidedMethod::TryFold,
                IteratorsSite::IteratorTryReduceTryFold,
            )],
            ProvidedMethod::All => &[(ProvidedMethod::TryFold, IteratorsSite::IteratorAllTryFold)],
            ProvidedMethod::Any => &[(ProvidedMethod::TryFold, IteratorsSite::IteratorAnyTryFold)],
            ProvidedMethod::Find => {
                &[(ProvidedMethod::TryFold, IteratorsSite::IteratorFindTryFold)]
            }
            ProvidedMethod::FindMap => &[(
                ProvidedMethod::TryFold,
                IteratorsSite::IteratorFindMapTryFold,
            )],
            ProvidedMethod::TryFind => &[(
                ProvidedMethod::TryFold,
                IteratorsSite::IteratorTryFindTryFold,
            )],
            ProvidedMethod::Position => &[(
                ProvidedMethod::TryFold,
                IteratorsSite::IteratorPositionTryFold,
            )],
            ProvidedMethod::AdvanceBackBy => &[(
                ProvidedMethod::TryRfold,
                IteratorsSite::IteratorAdvanceBackByTryRfold,
            )],
            ProvidedMethod::Rfind => &[(
                ProvidedMethod::TryRfold,
                IteratorsSite::IteratorRfindTryRfold,
            )],
            ProvidedMethod::Rposition => &[
                (
                    ProvidedMethod::TryRfold,
                    IteratorsSite::IteratorRpositionTryRfold,
                ),
                (ProvidedMethod::Len, IteratorsSite::IteratorRpositionLen),
            ],
            ProvidedMethod::Max => &[(ProvidedMethod::Reduce, IteratorsSite::IteratorMaxReduce)],
            ProvidedMethod::Min => &[(ProvidedMethod::Reduce, IteratorsSite::IteratorMinReduce)],
            ProvidedMethod::MaxBy => {
                &[(ProvidedMethod::Reduce, IteratorsSite::IteratorMaxByReduce)]
            }
            ProvidedMethod::MinBy => {
                &[(ProvidedMethod::Reduce, IteratorsSite::IteratorMinByReduce)]
            }
            ProvidedMethod::IsSortedBy => {
                &[(ProvidedMethod::All, IteratorsSite::IteratorIsSortedByAll)]
            }
            ProvidedMethod::Len => {
                &[(ProvidedMethod::SizeHint, IteratorsSite::IteratorLenSizeHint)]
            }
            ProvidedMethod::IsEmpty => &[(ProvidedMethod::Len, IteratorsSite::IteratorIsEmptyLen)],
            ProvidedMethod::PartitionInPlace => &[
                (
                    ProvidedMethod::Find,
                    IteratorsSite::IteratorPartitionInPlaceFind,
                ),
                (
                    ProvidedMethod::Rfind,
                    IteratorsSite::IteratorPartitionInPlaceRfind,
                ),
            ],
            ProvidedMethod::IsPartitioned => &[
                (ProvidedMethod::All, IteratorsSite::IteratorIsPartitionedAll),
                (ProvidedMethod::Any, IteratorsSite::IteratorIsPartitionedAny),
            ],
            ProvidedMethod::SizeHint
            | ProvidedMethod::StepBy
            | ProvidedMethod::Chain
            | ProvidedMethod::Zip
            | ProvidedMethod::Intersperse
            | ProvidedMethod::IntersperseWith
            | ProvidedMethod::Map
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
            | ProvidedMethod::TryFold
            | ProvidedMethod::Fold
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
            | ProvidedMethod::TryRfold
            | ProvidedMethod::Rfold => &[],
        };
        sites
            .iter()
            .find(|(called, _)| *called == reached)
            .map(|(_, site)| *site)
    }
}
