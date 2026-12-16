//! Where an adapter or a function of the library calls a closure it was handed, from more than
//! one line or after the call that takes it returns: the sites of the family past its others.

/// `sites!` of the family's enum, with the closures' sites after those it declares.
macro_rules! with_called_sites {
    ($(#[$attribute:meta])* pub enum $name:ident { $($declared:tt)* }) => {
        sites! {
            $(#[$attribute])*
            pub enum $name {
                $($declared)*
                /// `Filter::next`'s call of its closure. Each `..Called` site is where a
                /// function or an adapter of the library that calls a closure from more than
                /// one line, or after the call that takes it returns, calls it.
                FilterNextCalled,
                FilterNextBackCalled,
                FilterFoldCalled,
                FilterRfoldCalled,
                FilterTryFoldCalled,
                FilterTryRfoldCalled,
                FilterCountCalled,
                FilterMapNextCalled,
                FilterMapNextBackCalled,
                FilterMapFoldCalled,
                FilterMapRfoldCalled,
                FilterMapTryFoldCalled,
                FilterMapTryRfoldCalled,
                InspectNextCalled,
                InspectNextBackCalled,
                InspectFoldCalled,
                InspectRfoldCalled,
                InspectTryFoldCalled,
                InspectTryRfoldCalled,
                TakeWhileNextCalled,
                TakeWhileTryFoldCalled,
                SkipWhileNextCalled,
                MapWhileNextCalled,
                MapWhileTryFoldCalled,
                ScanNextCalled,
                ScanTryFoldCalled,
                RepeatWithNextCalled,
                RepeatWithTryFoldCalled,
                FromFnNextCalled,
                SuccessorsNextCalled,
                OnceWithNextCalled,
                SliceSplitNextCalled,
                SliceSplitNextBackCalled,
                SliceSplitInclusiveNextCalled,
                SliceSplitInclusiveNextBackCalled,
                SliceSplitMutNextCalled,
                SliceSplitMutNextBackCalled,
                SliceSplitInclusiveMutNextCalled,
                SliceSplitInclusiveMutNextBackCalled,
                ChunkByNextCalled,
                ChunkByNextBackCalled,
                ChunkByMutNextCalled,
                ChunkByMutNextBackCalled,
                BinarySearchByLoopCalled,
                BinarySearchByEndCalled,
                DequeBinarySearchByBackCalled,
                DedupByFirstCalled,
                DedupByRestCalled,
                DequeRetainMutFrontCalled,
                DequeRetainMutBackCalled,
                ChainFoldFirstCalled,
                ChainRfoldFirstCalled,
                ArrayFoldCalled,
                ArrayRfoldCalled,
                CopiedFoldCalled,
                CopiedRfoldCalled,
                SortByKeyLeftCalled,
                SortByKeyRightCalled,
                SortUnstableByKeyLeftCalled,
                SortUnstableByKeyRightCalled,
                SelectNthUnstableByKeyLeftCalled,
                SelectNthUnstableByKeyRightCalled,
                StrPatternPredicateCalled,
                ThreadSpawnCalled,
                VecExtractIfNextCalled,
                LinkedListExtractIfNextCalled,
                HashMapExtractIfNextCalled,
                HashSetExtractIfNextCalled,
                BtreeMapExtractIfNextCalled,
                BtreeSetExtractIfNextCalled,
            }
        }
    };
}

pub(super) use with_called_sites;
