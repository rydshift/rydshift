use std::cell::RefCell;
use std::hint::black_box;
use std::io;
use std::rc::Rc;

use super::record_caught;

mod adapters;
mod collected;
mod consumed;
mod consumers;
mod folds;
mod for_eached;
mod tracked;

use tracked::{
    CountedIterator, TrackedAdvance, TrackedCallable, TrackedClone, TrackedComparison,
    TrackedIterator, TrackedPredicate, TrackedReached, TrackedReachedBy, UNITS,
    arithmetic_enumerate, tracked_iterator,
};

/// The sites that overflow only once more than `usize::MAX` items are counted, which no
/// machine steps through: their counts live in the standard library's closures, out of reach of
/// an iterator's own `fold` and `try_fold`. The driver still locates them.
pub(super) const UNREACHABLE: &[&str] = &["iteratorCountAdd", "iteratorPositionAdd"];

/// The oracle field of an iterators site.
pub(super) fn field(name: &str) -> Option<&'static str> {
    same_named_fields!("iterators", name;
        "integerSumI8Overflow", "integerSumI16Overflow", "integerSumI32Overflow",
        "integerSumI64Overflow", "integerSumI128Overflow", "integerSumIsizeOverflow",
        "integerSumU8Overflow", "integerSumU16Overflow", "integerSumU32Overflow",
        "integerSumU64Overflow", "integerSumU128Overflow", "integerSumUsizeOverflow",
        "integerProductI8Overflow", "integerProductI16Overflow", "integerProductI32Overflow",
        "integerProductI64Overflow", "integerProductI128Overflow", "integerProductIsizeOverflow",
        "integerProductU8Overflow", "integerProductU16Overflow", "integerProductU32Overflow",
        "integerProductU64Overflow", "integerProductU128Overflow", "integerProductUsizeOverflow",
        "exactSizeIteratorLen", "exactSizeAdvanceBackBy", "zipNextBackMismatch", "durationSum",
        "stepForward", "stepByZero", "rangeCountOverflow", "zipClone",
        "takeClone", "skipClone", "enumerateClone", "revClone", "stepByClone", "peekableClone",
        "mapClone", "mapClosureCall", "mapFoldClosureCall", "mapTryFoldClosureCall",
        "mapItemClosureCall", "filterClone", "filterMapClone", "mapWhileClone", "inspectClone",
        "takeWhileClone", "skipWhileClone", "repeatClone", "repeatNInnerCloneElement",
        "successorsClone", "fromFnClone", "repeatWithClone", "chunkByClone", "sliceSplitClone", "sliceSplitInclusiveClone", "scanClone", "cycleClone", "cycleNewClone",
        "cycleNextClone", "cycleTryFoldClone",
        "cycleAdvanceByClone", "clonedItemClone", "clonedOptionClone", "clonedFoldClone",
        "clonedRfoldClone", "clonedTryFoldClone", "repeatNextClone", "repeatNNextClone",
        "iteratorEqItem", "iteratorPartialCmpItem", "peekableNextIfEq", "iteratorCountAdd",
        "iteratorPositionAdd", "iteratorNthAdvanceBy",
        "iteratorNthBackAdvanceBackBy",
        "iteratorNeEq", "iteratorEqEqBy", "iteratorLtPartialCmp", "iteratorLePartialCmp",
        "iteratorGtPartialCmp", "iteratorGePartialCmp", "iteratorPartialCmpPartialCmpBy",
        "iteratorCmpCmpBy", "iteratorIsSortedIsSortedBy", "iteratorMaxByKeyMap",
        "iteratorMinByKeyMap", "iteratorIsSortedByKeyMap",
        "iteratorCountFold", "iteratorLastFold", "iteratorForEachFold", "iteratorPartitionFold",
        "iteratorReduceFold", "iteratorAdvanceByTryFold", "iteratorTryForEachTryFold", "iteratorTryReduceTryFold",
        "iteratorAllTryFold", "iteratorAnyTryFold", "iteratorFindTryFold", "iteratorFindMapTryFold",
        "iteratorTryFindTryFold", "iteratorPositionTryFold", "iteratorAdvanceBackByTryRfold", "iteratorRfindTryRfold", "iteratorRpositionTryRfold",
        "iteratorMaxReduce", "iteratorMinReduce", "iteratorMaxByReduce", "iteratorMinByReduce",
        "iteratorIsSortedByAll", "iteratorRpositionLen", "iteratorLenSizeHint", "iteratorIsEmptyLen",
        "iteratorPartitionInPlaceFind", "iteratorPartitionInPlaceRfind",
        "iteratorFoldNext", "iteratorTryFoldNext", "iteratorNthNext", "iteratorReduceNext",
        "iteratorTryReduceNext", "iteratorIsSortedByNext", "iteratorCompareOtherNext", "iteratorCompareRestNext",
        "iteratorRfoldNextBack", "iteratorTryRfoldNextBack", "iteratorNthBackNextBack", "vecFromIterNext",
        "vecFromIterSizeHint", "vecExtendNext", "vecExtendSizeHint", "vecDequeExtendNext",
        "vecDequeExtendSizeHint", "vecDequeExtendHeldNext", "stringExtendSizeHint", "hashMapExtendSizeHint", "stringFromStringsNext", "stringFromCowsNext",
        "tupleExtendSizeHint", "tupleExtendForEach", "unitExtendForEach", "stringExtendCharsForEach",
        "stringExtendStrsForEach", "stringExtendBoxesForEach", "stringExtendStringsForEach",
        "stringExtendCowsForEach", "hashMapExtendForEach", "hashMapExtendHalfSizeHint",
        "btreeMapExtendForEach", "btreeSetExtendForEach", "linkedListExtendForEach", "pathBufExtendForEach",
        "unitFromIterForEach", "osStringExtendStringsNext", "osStringExtendStrsNext", "osStringExtendCowsNext",
        "osStringFromStringsNext", "osStringFromStrsNext", "osStringFromCowsNext", "debugListEntriesNext",
        "debugSetEntriesNext", "debugMapEntriesNext",
        "genericShuntSizeHint", "genericShuntTryFoldTryFold",
        "iteratorIsPartitionedAll", "iteratorIsPartitionedAny",
        "mapNextNext", "mapTryFoldTryFold", "mapSizeHintSizeHint", "mapFoldFold",
        "mapNextBackNextBack", "mapTryRfoldTryRfold", "mapRfoldRfold", "mapLenLen",
        "mapIsEmptyIsEmpty", "filterNextFind", "filterTryFoldTryFold", "filterSizeHintSizeHint",
        "filterCountSizeHint", "filterFoldFold", "filterNextBackRfind", "filterTryRfoldTryRfold",
        "filterRfoldRfold", "filterMapNextFindMap", "filterMapTryFoldTryFold", "filterMapSizeHintSizeHint",
        "filterMapFoldFold", "filterMapNextBackTryRfold", "filterMapTryRfoldTryRfold", "filterMapRfoldRfold",
        "enumerateNextNext", "enumerateNthNth", "enumerateAdvanceByAdvanceBy", "enumerateSizeHintSizeHint",
        "enumerateFoldFold", "enumerateTryFoldTryFold", "enumerateNextBackNextBack", "enumerateNextBackLen",
        "enumerateNthBackNthBack", "enumerateNthBackLen", "enumerateAdvanceBackByAdvanceBackBy", "enumerateRfoldLen",
        "enumerateRfoldRfold", "enumerateTryRfoldLen", "enumerateTryRfoldTryRfold", "enumerateLenLen",
        "enumerateIsEmptyIsEmpty", "peekableNextNext", "peekableNthNthIter1", "peekableTryFoldTryFold",
        "peekableSizeHintSizeHint", "peekableFoldFold", "peekableNextBackNextBackIter1", "peekableTryRfoldTryRfoldIter1",
        "peekableRfoldRfoldIter1", "skipWhileNextFind", "skipWhileTryFoldTryFold", "skipWhileSizeHintSizeHint",
        "skipWhileFoldFold", "takeWhileNextNext", "takeWhileTryFoldTryFold", "takeWhileSizeHintSizeHint",
        "mapWhileNextNext", "mapWhileTryFoldTryFold", "mapWhileSizeHintSizeHint", "skipNextNth",
        "skipNextNext", "skipNthNthIter1", "skipAdvanceByAdvanceByIter1", "skipSizeHintSizeHint",
        "skipCountNth", "skipLastNth", "skipFoldNth", "skipFoldFold",
        "skipTryFoldNth", "skipTryFoldTryFold", "skipNextBackNextBack", "skipNthBackNthBackIter1",
        "skipAdvanceBackByAdvanceBackBy", "skipNthBackNthBackIter2", "skipTryRfoldTryRfold", "takeNextNext",
        "takeNthNthIter1", "takeAdvanceByAdvanceBy", "takeSizeHintSizeHint", "takeCountAdvanceBy",
        "takeTryFoldTryFold", "takeNthNthIter2", "takeForEachTryFold", "takeNextBackLen",
        "takeNextBackNthBack", "takeNthBackLen", "takeNthBackNthBackIter1", "takeAdvanceBackByLen",
        "takeAdvanceBackByAdvanceBackBy", "takeNthBackNthBackIter2", "takeRfoldLen", "takeRfoldNthBack",
        "takeRfoldRfold", "takeTryRfoldLen", "takeTryRfoldNthBack", "takeTryRfoldTryRfold",
        "stepByImplNextNth", "stepByImplNthNext", "stepByImplNthNthIter1", "stepByImplTryFoldNext",
        "stepByImplTryFoldNth", "stepByImplSizeHintSizeHint", "stepByImplFoldNext", "stepByImplFoldNth",
        "stepByNextBackIndexLen", "stepByBackImplNextBackNthBack", "stepByBackImplNthBackNthBack", "stepByBackImplTryRfoldNthBack",
        "stepByBackImplRfoldNthBack", "scanNextNext", "scanTryFoldTryFold", "scanSizeHintSizeHint",
        "inspectNextNext", "inspectTryFoldTryFold", "inspectSizeHintSizeHint", "inspectFoldFold",
        "inspectNextBackNextBack", "inspectTryRfoldTryRfold", "inspectRfoldRfold", "inspectLenLen",
        "inspectIsEmptyIsEmpty", "fnShimNext", "fuseImplNthNth", "fuseImplAdvanceByAdvanceBy",
        "fuseSizeHintSizeHint", "fuseFoldFold", "fuseImplTryFoldTryFold", "fuseImplFindFind",
        "fuseImplNextBackNextBack", "fuseImplNthBackNthBack", "fuseImplTryRfoldTryRfold", "fuseRfoldRfold",
        "fuseImplRfindRfind", "fuseLenLen", "fuseIsEmptyIsEmpty", "revNextNextBack",
        "revNthNthBack", "revAdvanceByAdvanceBackBy", "revSizeHintSizeHint", "revFoldRfold",
        "revTryFoldTryRfold", "revFindRfind", "revNextBackNext", "revNthBackNth",
        "revAdvanceBackByAdvanceBy", "revRfoldFold", "revTryRfoldTryFold", "revRfindFind",
        "revLenLen", "revIsEmptyIsEmpty", "chainNextNext", "chainNthAdvanceBy",
        "chainNthNth", "chainAdvanceByAdvanceByA1", "chainAdvanceByAdvanceByB2", "chainSizeHintSizeHintA1",
        "chainSizeHintSizeHintB2", "chainNthNext", "chainFoldFoldA1", "chainFoldFoldB2",
        "chainTryFoldTryFoldA1", "chainTryFoldTryFoldB2", "chainFindFindA1", "chainFindFindInner2",
        "chainNextBackNextBackB1", "chainNthBackAdvanceBackBy", "chainNthBackNthBack", "chainAdvanceBackByAdvanceBackByB1",
        "chainAdvanceBackByAdvanceBackByA2", "chainNthBackNextBack", "chainRfoldRfoldB1", "chainRfoldRfoldA2",
        "chainTryRfoldTryRfoldB1", "chainTryRfoldTryRfoldA2", "chainRfindRfindB1", "chainRfindRfindInner2",
        "peekablePeekNext", "peekablePeekMutNext", "zipGetUncheckedNext", "zipImplSizeHintSizeHintA1",
        "zipImplSizeHintSizeHintB2", "zipGetUncheckedLen", "zipGetUncheckedNextBack", "cycleNextNextIter1",
        "cycleAdvanceByAdvanceByIter1", "cycleSizeHintSizeHint", "cycleAdvanceByAdvanceByIter2", "cycleTryFoldTryFoldIter1",
        "cycleTryFoldTryFoldIter2", "flattenCompatAdvanceByAdvanceBy", "flattenCompatFoldFold", "flattenCompatTryFoldTryFold",
        "flattenCompatNextBackNextBackB1", "flattenCompatAdvanceBackByAdvanceBackBy", "flattenCompatRfoldRfold", "flattenCompatTryRfoldTryRfold",
        "mutRefSizeHintSizeHint", "mutRefTryFoldTryFold", "mutRefNextNext", "mutRefTryRfoldTryRfold",
        "copiedNextNext", "copiedNthNth", "copiedAdvanceByAdvanceBy", "copiedSizeHintSizeHint",
        "copiedFoldFold", "copiedTryFoldTryFold", "copiedNextBackNextBack", "copiedAdvanceBackByAdvanceBackBy",
        "copiedRfoldRfold", "copiedTryRfoldTryRfold", "copiedLenLen", "copiedIsEmptyIsEmpty",
        "clonedNextNext", "clonedTryFoldTryFold", "clonedSizeHintSizeHint", "clonedNextBackNextBack",
        "clonedTryRfoldTryRfold", "clonedLenLen", "clonedIsEmptyIsEmpty", "mutRefNthNth",
        "mutRefAdvanceByAdvanceBy", "mutRefNextBackNextBack", "mutRefNthBackNthBack", "mutRefAdvanceBackByAdvanceBackBy",
        "mutRefLenLen", "mutRefIsEmptyIsEmpty", "boxNextNext", "boxNthNth",
        "boxSizeHintSizeHint", "boxNextBackNextBack", "boxNthBackNthBack", "boxLenLen",
        "boxIsEmptyIsEmpty", "peekableNthNthIter2", "peekableNextBackNextBackIter2", "peekableTryRfoldTryRfoldIter2",
        "peekableRfoldRfoldIter2", "fusedImplNextNext", "fusedImplNthNth", "fusedImplAdvanceByAdvanceBy",
        "fusedImplTryFoldTryFold", "fusedImplFindFind", "fusedImplNextBackNextBack", "fusedImplNthBackNthBack",
        "fusedImplTryRfoldTryRfold", "fusedImplRfindRfind", "skipNthNthIter2", "skipNthNthIter3",
        "skipAdvanceByAdvanceByIter2", "stepByImplNthNthIter2", "stepByImplNthNthIter3", "chainSizeHintSizeHintB3",
        "chainSizeHintSizeHintA4", "chainNextBackNextBackInner2", "cycleNextNextIter2", "cycleTryFoldTryFoldIter3",
        "fnShimSizeHint", "flattenCompatNextBackNextBackF2",
        "peekableCountAdd", "chainCountAdd",
        "flattenCountIteratorAdd", "enumerateNextAdd", "enumerateNthPositionAdd",
        "enumerateNthCountAdd", "enumerateAdvanceByAdd", "enumerateFoldAdd",
        "enumerateTryFoldAdd", "iteratorIsSortedCompare", "zipCloneB", "scanCloneState",
        "cycleCloneIter", "collectFromIter", "sumSum", "productProduct",
        "extendOneExtend", "extendOneUncheckedExtendOne", "partitionExtendOneLeft", "partitionExtendOneRight", "tupleExtendOne",
        "tupleExtendReserve", "singleExtendExtend", "singleExtendOne", "singleExtendReserve",
        "singleFromIterExtend",
    )
}

fn record_clone<I: Clone>(name: &str, make: impl FnOnce(&Rc<RefCell<u8>>) -> I) -> io::Result<()> {
    record_caught(name, || {
        let cell = Rc::new(RefCell::new(0));
        let iterator = make(&cell);
        let _borrow = cell.borrow_mut();
        let _copy = iterator.clone();
    })
}

fn record_clone_sites() -> io::Result<()> {
    record_caught("mapClosureCall", || {
        let mapped = #[track_caller]
        |()| assert!(black_box(false), "location oracle probe");
        let _item = std::iter::once(()).map(mapped).next();
    })?;
    record_caught("mapFoldClosureCall", || {
        let mapped = #[track_caller]
        |()| assert!(black_box(false), "location oracle probe");
        std::iter::once(()).map(mapped).fold((), |(), ()| ());
    })?;
    record_caught("mapTryFoldClosureCall", || {
        let mapped = #[track_caller]
        |()| assert!(black_box(false), "location oracle probe");
        let _result: Option<()> = std::iter::once(())
            .map(mapped)
            .try_fold((), |(), ()| Some(()));
    })?;
    record_caught("mapItemClosureCall", || {
        let mapped = #[track_caller]
        |_: &()| assert!(black_box(false), "location oracle probe");
        let _item = [()].iter().map(mapped).zip([()].iter()).next();
    })?;
    record_clone("zipClone", |cell| {
        tracked_iterator(cell).zip(std::iter::empty::<()>())
    })?;
    record_clone("zipCloneB", |cell| {
        TrackedIterator {
            cell: Rc::clone(cell),
            remaining: 1,
        }
        .zip(tracked_iterator(cell))
    })?;
    record_clone("takeClone", |cell| tracked_iterator(cell).take(0))?;
    record_clone("skipClone", |cell| {
        tracked_iterator(cell).skip(black_box(0))
    })?;
    record_clone("enumerateClone", |cell| tracked_iterator(cell).enumerate())?;
    record_clone("revClone", |cell| tracked_iterator(cell).rev())?;
    record_clone("stepByClone", |cell| tracked_iterator(cell).step_by(1))?;
    record_clone("peekableClone", |cell| tracked_iterator(cell).peekable())?;
    record_clone("mapClone", |cell| tracked_iterator(cell).map(Some))?;
    record_clone("filterClone", |cell| {
        tracked_iterator(cell).filter(|_| true)
    })?;
    record_clone("filterMapClone", |cell| {
        tracked_iterator(cell).filter_map(Some)
    })?;
    record_clone("mapWhileClone", |cell| {
        tracked_iterator(cell).map_while(Some)
    })?;
    record_clone("inspectClone", |cell| {
        tracked_iterator(cell).inspect(|_| {})
    })?;
    record_clone("takeWhileClone", |cell| {
        tracked_iterator(cell).take_while(|_| true)
    })?;
    record_clone("skipWhileClone", |cell| {
        tracked_iterator(cell).skip_while(|_| true)
    })?;
    record_clone("repeatClone", |cell| {
        std::iter::repeat(TrackedClone(Rc::clone(cell)))
    })?;
    record_clone("successorsClone", |cell| {
        std::iter::successors(Some(()), TrackedCallable(Rc::clone(cell)))
    })?;
    record_clone("fromFnClone", |cell| {
        std::iter::from_fn(TrackedCallable(Rc::clone(cell)))
    })?;
    record_clone("repeatWithClone", |cell| {
        std::iter::repeat_with(TrackedCallable(Rc::clone(cell)))
    })?;
    record_clone("chunkByClone", |cell| {
        UNITS.chunk_by(TrackedPredicate(Rc::clone(cell)))
    })?;
    record_clone("sliceSplitClone", |cell| {
        UNITS.split(TrackedPredicate(Rc::clone(cell)))
    })?;
    record_clone("sliceSplitInclusiveClone", |cell| {
        UNITS.split_inclusive(TrackedPredicate(Rc::clone(cell)))
    })?;
    record_clone("repeatNInnerCloneElement", |cell| {
        std::iter::repeat_n(TrackedClone(Rc::clone(cell)), 1)
    })?;
    record_clone("scanClone", |cell| {
        tracked_iterator(cell).scan((), |_, value| Some(value))
    })?;
    record_clone("scanCloneState", |cell| {
        std::iter::empty::<()>().scan(TrackedClone(Rc::clone(cell)), |_, value| Some(value))
    })?;
    record_caught("repeatNextClone", || {
        let cell = Rc::new(RefCell::new(0));
        let mut iterator = std::iter::repeat(TrackedClone(Rc::clone(&cell)));
        let _borrow = cell.borrow_mut();
        let _item = iterator.next();
    })?;
    record_caught("repeatNNextClone", || {
        let cell = Rc::new(RefCell::new(0));
        let mut iterator = std::iter::repeat_n(TrackedClone(Rc::clone(&cell)), 2);
        let _borrow = cell.borrow_mut();
        let _item = iterator.next();
    })?;
    Ok(())
}

fn record_cycle_sites() -> io::Result<()> {
    record_clone("cycleClone", |cell| tracked_iterator(cell).cycle())?;
    record_caught("cycleCloneIter", || {
        // The original still has its item, so only the clone of what runs reads the cell.
        let cell = Rc::new(RefCell::new(0));
        let mut iterator = TrackedIterator {
            cell: Rc::clone(&cell),
            remaining: 1,
        }
        .cycle();
        let _item = iterator.next();
        let _borrow = cell.borrow_mut();
        let _copy = iterator.clone();
    })?;
    record_caught("cycleNewClone", || {
        let cell = Rc::new(RefCell::new(0));
        let _borrow = cell.borrow_mut();
        let _iterator = tracked_iterator(&cell).cycle();
    })?;
    record_caught("cycleNextClone", || {
        let cell = Rc::new(RefCell::new(0));
        let mut iterator = tracked_iterator(&cell).cycle();
        let _borrow = cell.borrow_mut();
        let _item = iterator.next();
    })?;
    record_caught("cycleTryFoldClone", || {
        let cell = Rc::new(RefCell::new(0));
        let mut iterator = tracked_iterator(&cell).cycle();
        let _borrow = cell.borrow_mut();
        let _result: Option<()> = iterator.try_fold((), |(), ()| Some(()));
    })?;
    record_caught("cycleAdvanceByClone", || {
        let cell = Rc::new(RefCell::new(0));
        let mut iterator = tracked_iterator(&cell).cycle();
        let _borrow = cell.borrow_mut();
        let _advanced = iterator.advance_by(1);
    })?;
    Ok(())
}

fn record_cloned_sites() -> io::Result<()> {
    record_caught("clonedOptionClone", || {
        let cell = Rc::new(RefCell::new(0));
        let values = [TrackedClone(Rc::clone(&cell))];
        let mut iterator = values.iter().cloned();
        let _borrow = cell.borrow_mut();
        let _item = iterator.next();
    })?;
    record_caught("clonedFoldClone", || {
        let cell = Rc::new(RefCell::new(0));
        let values = [TrackedClone(Rc::clone(&cell))];
        let iterator = values.iter().cloned();
        let _borrow = cell.borrow_mut();
        iterator.fold((), |(), _| ());
    })?;
    record_caught("clonedRfoldClone", || {
        let cell = Rc::new(RefCell::new(0));
        let values = [TrackedClone(Rc::clone(&cell))];
        let iterator = values.iter().cloned();
        let _borrow = cell.borrow_mut();
        iterator.rfold((), |(), _| ());
    })?;
    record_caught("clonedTryFoldClone", || {
        let cell = Rc::new(RefCell::new(0));
        let values = [TrackedClone(Rc::clone(&cell))];
        let mut iterator = values.iter().cloned();
        let _borrow = cell.borrow_mut();
        let _result: Option<()> = iterator.try_fold((), |(), _| Some(()));
    })?;
    record_caught("clonedItemClone", || {
        let cell = Rc::new(RefCell::new(0));
        let values = [TrackedClone(Rc::clone(&cell))];
        let mut iterator = values.iter().cloned().zip(std::iter::repeat(()));
        let _borrow = cell.borrow_mut();
        let _item = iterator.next();
    })?;
    Ok(())
}

fn record_comparison_sites() -> io::Result<()> {
    record_caught("iteratorEqItem", || {
        let left = Rc::new(RefCell::new(0));
        let right = Rc::new(RefCell::new(0));
        let _borrow = left.borrow_mut();
        let _equal = std::iter::once(TrackedComparison(Rc::clone(&left)))
            .eq(std::iter::once(TrackedComparison(right)));
    })?;
    record_caught("iteratorPartialCmpItem", || {
        let left = Rc::new(RefCell::new(0));
        let right = Rc::new(RefCell::new(0));
        let _borrow = left.borrow_mut();
        let _ordering = std::iter::once(TrackedComparison(Rc::clone(&left)))
            .partial_cmp(std::iter::once(TrackedComparison(right)));
    })?;
    record_caught("peekableNextIfEq", || {
        let left = Rc::new(RefCell::new(0));
        let mut iterator = std::iter::once(TrackedComparison(Rc::clone(&left))).peekable();
        let _borrow = left.borrow_mut();
        let _item = iterator.next_if_eq(&TrackedComparison(Rc::new(RefCell::new(0))));
    })?;
    // The defaults of `nth` and `nth_back` reach an impl's own `advance_by` and `advance_back_by`.
    record_caught("iteratorNthAdvanceBy", || {
        let cell = Rc::new(RefCell::new(0));
        let _borrow = cell.borrow_mut();
        let _item = TrackedAdvance(Rc::clone(&cell)).nth(1);
    })?;
    record_caught("iteratorNthBackAdvanceBackBy", || {
        let cell = Rc::new(RefCell::new(0));
        let _borrow = cell.borrow_mut();
        let _item = TrackedAdvance(Rc::clone(&cell)).nth_back(1);
    })?;
    record_caught("iteratorIsSortedCompare", || {
        let left = Rc::new(RefCell::new(0));
        let values = [
            TrackedComparison(Rc::clone(&left)),
            TrackedComparison(Rc::new(RefCell::new(0))),
        ];
        let _borrow = left.borrow_mut();
        let _sorted = values.into_iter().is_sorted();
    })?;
    Ok(())
}

fn record_enumerate_sites() -> io::Result<()> {
    record_caught("enumerateNextAdd", || {
        let _item = arithmetic_enumerate().next();
    })?;
    record_caught("enumerateNthPositionAdd", || {
        let _item = arithmetic_enumerate().nth(1);
    })?;
    record_caught("enumerateNthCountAdd", || {
        let _item = arithmetic_enumerate().nth(black_box(0));
    })?;
    record_caught("enumerateAdvanceByAdd", || {
        let _advanced = arithmetic_enumerate().advance_by(1);
    })?;
    record_caught("enumerateFoldAdd", || {
        arithmetic_enumerate().fold((), |(), _| ());
    })?;
    record_caught("enumerateTryFoldAdd", || {
        let _result: Option<()> = arithmetic_enumerate().try_fold((), |(), _| Some(()));
    })?;
    Ok(())
}

fn record_count_sites() -> io::Result<()> {
    record_caught("peekableCountAdd", || {
        let mut iterator = CountedIterator(true).peekable();
        let _peeked = iterator.peek();
        let _count = iterator.count();
    })?;
    record_caught("chainCountAdd", || {
        let _count = std::iter::repeat_n((), usize::MAX)
            .chain(std::iter::once(()))
            .count();
    })?;
    record_caught("flattenCountIteratorAdd", || {
        let iterators = [
            std::iter::repeat_n((), usize::MAX),
            std::iter::repeat_n((), usize::MAX),
        ];
        let _count = iterators.into_iter().flatten().count();
    })?;
    Ok(())
}

/// Where a default calls an impl's own method it reaches, which reports there where it tracks
/// its caller: each with the cell it reads borrowed.
fn record_reached_sites() -> io::Result<()> {
    fn reached(name: &str, call: impl FnOnce(TrackedReached)) -> io::Result<()> {
        record_caught(name, || {
            let cell = Rc::new(RefCell::new(0));
            let _borrow = cell.borrow_mut();
            call(TrackedReached(Rc::clone(&cell)));
        })
    }
    fn reached_by(name: &str, call: impl FnOnce(TrackedReachedBy)) -> io::Result<()> {
        record_caught(name, || {
            let cell = Rc::new(RefCell::new(0));
            let _borrow = cell.borrow_mut();
            call(TrackedReachedBy(Rc::clone(&cell)));
        })
    }
    let none = std::iter::empty::<u32>;
    reached("iteratorNeEq", |items| {
        let _answer = items.ne(none());
    })?;
    reached("iteratorLtPartialCmp", |items| {
        let _answer = items.lt(none());
    })?;
    reached("iteratorLePartialCmp", |items| {
        let _answer = items.le(none());
    })?;
    reached("iteratorGtPartialCmp", |items| {
        let _answer = items.gt(none());
    })?;
    reached("iteratorGePartialCmp", |items| {
        let _answer = items.ge(none());
    })?;
    reached("iteratorCmpCmpBy", |items| {
        let _answer = items.cmp(none());
    })?;
    reached("iteratorIsSortedIsSortedBy", |items| {
        let _answer = items.is_sorted();
    })?;
    reached("iteratorMaxByKeyMap", |items| {
        let _answer = items.max_by_key(|value| *value);
    })?;
    reached("iteratorMinByKeyMap", |items| {
        let _answer = items.min_by_key(|value| *value);
    })?;
    reached("iteratorIsSortedByKeyMap", |items| {
        let _answer = items.is_sorted_by_key(|value| value);
    })?;
    reached_by("iteratorEqEqBy", |items| {
        let _answer = items.eq(none());
    })?;
    reached_by("iteratorPartialCmpPartialCmpBy", |items| {
        let _answer = items.partial_cmp(none());
    })?;
    Ok(())
}

pub(super) fn record_cases() -> io::Result<()> {
    record_reached_sites()?;
    folds::record_fold_sites()?;
    consumers::record_consumer_sites()?;
    consumed::record_consumed_sites()?;
    for_eached::record_for_each_sites()?;
    adapters::record_adapter_sites()?;
    record_clone_sites()?;
    collected::record_collected_sites()?;
    collected::record_extension_sites()?;
    record_cycle_sites()?;
    record_cloned_sites()?;
    record_comparison_sites()?;
    record_enumerate_sites()?;
    record_count_sites()?;
    Ok(())
}
