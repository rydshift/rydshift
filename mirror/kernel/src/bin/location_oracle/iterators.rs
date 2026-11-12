use std::cell::RefCell;
use std::hint::black_box;
use std::io;
use std::rc::Rc;

use super::record_caught;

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
        "mapClone", "mapClosureCall", "filterClone", "filterMapClone", "mapWhileClone", "inspectClone",
        "takeWhileClone", "skipWhileClone", "repeatClone", "repeatNInnerCloneElement",
        "successorsClone", "fromFnClone", "repeatWithClone", "chunkByClone", "sliceSplitClone", "sliceSplitInclusiveClone", "scanClone", "cycleClone", "cycleNewClone",
        "cycleNextClone", "cycleTryFoldClone",
        "cycleAdvanceByClone", "clonedItemClone", "clonedOptionClone", "clonedFoldClone",
        "clonedRfoldClone", "clonedTryFoldClone", "repeatNextClone", "repeatNNextClone",
        "iteratorEqItem", "iteratorPartialCmpItem", "peekableNextIfEq", "iteratorCountAdd",
        "iteratorPositionAdd", "peekableCountAdd", "chainCountAdd",
        "flattenCountIteratorAdd", "enumerateNextAdd", "enumerateNthPositionAdd",
        "enumerateNthCountAdd", "enumerateAdvanceByAdd", "enumerateFoldAdd",
        "enumerateTryFoldAdd", "iteratorIsSortedCompare", "zipCloneB", "scanCloneState",
        "cycleCloneIter",
    )
}

struct TrackedClone(Rc<RefCell<u8>>);

impl Clone for TrackedClone {
    #[track_caller]
    fn clone(&self) -> Self {
        Self(Rc::new(self.0.as_ref().clone()))
    }
}

struct TrackedCallable(Rc<RefCell<u8>>);

impl Clone for TrackedCallable {
    #[track_caller]
    fn clone(&self) -> Self {
        Self(Rc::new(self.0.as_ref().clone()))
    }
}

impl FnOnce<()> for TrackedCallable {
    type Output = Option<()>;

    extern "rust-call" fn call_once(self, _arguments: ()) -> Self::Output {
        None
    }
}

impl FnMut<()> for TrackedCallable {
    extern "rust-call" fn call_mut(&mut self, _arguments: ()) -> Self::Output {
        None
    }
}

impl<'value> FnOnce<(&'value (),)> for TrackedCallable {
    type Output = Option<()>;

    extern "rust-call" fn call_once(self, _arguments: (&'value (),)) -> Self::Output {
        None
    }
}

impl<'value> FnMut<(&'value (),)> for TrackedCallable {
    extern "rust-call" fn call_mut(&mut self, _arguments: (&'value (),)) -> Self::Output {
        None
    }
}

/// What a slice is split by, whose clone panics at the caller's location while the cell is
/// borrowed.
struct TrackedPredicate(Rc<RefCell<u8>>);

impl Clone for TrackedPredicate {
    #[track_caller]
    fn clone(&self) -> Self {
        Self(Rc::new(self.0.as_ref().clone()))
    }
}

impl<'value> FnOnce<(&'value (),)> for TrackedPredicate {
    type Output = bool;

    extern "rust-call" fn call_once(self, _arguments: (&'value (),)) -> Self::Output {
        false
    }
}

impl<'value> FnMut<(&'value (),)> for TrackedPredicate {
    extern "rust-call" fn call_mut(&mut self, _arguments: (&'value (),)) -> Self::Output {
        false
    }
}

impl<'left, 'right> FnOnce<(&'left (), &'right ())> for TrackedPredicate {
    type Output = bool;
    extern "rust-call" fn call_once(self, _arguments: (&'left (), &'right ())) -> bool {
        false
    }
}

impl<'left, 'right> FnMut<(&'left (), &'right ())> for TrackedPredicate {
    extern "rust-call" fn call_mut(&mut self, _arguments: (&'left (), &'right ())) -> bool {
        false
    }
}

/// The slice the predicate splits.
static UNITS: [(); 1] = [()];

/// An iterator whose clone, once it has no items left, clones the cell its clones share, which
/// panics at the caller's location while the cell is borrowed.
struct TrackedIterator {
    cell: Rc<RefCell<u8>>,
    remaining: usize,
}

impl Clone for TrackedIterator {
    #[track_caller]
    fn clone(&self) -> Self {
        if self.remaining == 0 {
            let _copy = self.cell.as_ref().clone();
        }
        Self {
            cell: Rc::clone(&self.cell),
            remaining: self.remaining,
        }
    }
}

impl Iterator for TrackedIterator {
    type Item = ();

    fn next(&mut self) -> Option<()> {
        if self.remaining == 0 {
            return None;
        }
        self.remaining -= 1;
        Some(())
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        (self.remaining, Some(self.remaining))
    }
}

impl DoubleEndedIterator for TrackedIterator {
    fn next_back(&mut self) -> Option<()> {
        self.next()
    }
}

impl ExactSizeIterator for TrackedIterator {}

struct TrackedComparison(Rc<RefCell<u8>>);

impl PartialEq for TrackedComparison {
    #[track_caller]
    fn eq(&self, other: &Self) -> bool {
        self.0.as_ref().eq(other.0.as_ref())
    }
}

impl PartialOrd for TrackedComparison {
    #[track_caller]
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        self.0.as_ref().partial_cmp(other.0.as_ref())
    }
}

struct ArithmeticIterator(bool);

impl Iterator for ArithmeticIterator {
    type Item = ();

    fn next(&mut self) -> Option<()> {
        if self.0 {
            return None;
        }
        self.0 = true;
        Some(())
    }

    fn nth(&mut self, _: usize) -> Option<()> {
        self.next()
    }
    fn advance_by(&mut self, _: usize) -> Result<(), std::num::NonZero<usize>> {
        Ok(())
    }
}

struct CountedIterator(bool);

impl Iterator for CountedIterator {
    type Item = ();

    fn next(&mut self) -> Option<()> {
        if !self.0 {
            return None;
        }
        self.0 = false;
        Some(())
    }

    fn count(self) -> usize {
        usize::MAX
    }
}

fn tracked_iterator(cell: &Rc<RefCell<u8>>) -> TrackedIterator {
    TrackedIterator {
        cell: Rc::clone(cell),
        remaining: 0,
    }
}

fn arithmetic_enumerate() -> std::iter::Enumerate<ArithmeticIterator> {
    let mut iterator = ArithmeticIterator(false).enumerate();
    let _advanced = iterator.advance_by(usize::MAX);
    iterator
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

pub(super) fn record_cases() -> io::Result<()> {
    record_clone_sites()?;
    record_cycle_sites()?;
    record_cloned_sites()?;
    record_comparison_sites()?;
    record_enumerate_sites()?;
    record_count_sites()?;
    Ok(())
}
