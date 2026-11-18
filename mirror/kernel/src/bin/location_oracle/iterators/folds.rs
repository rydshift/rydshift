//! Where the library's defaults call an iterator's own `fold`, `try_fold` and `try_rfold`: each
//! iterator here tracks its caller in one of them, which panics on a borrow its caller holds.

use std::cell::RefCell;
use std::io;
use std::ops::Try;
use std::rc::Rc;

use super::record_caught;

/// An iterator whose own `fold` tracks its caller.
struct TrackedFold(Rc<RefCell<u8>>);

impl Iterator for TrackedFold {
    type Item = u32;

    fn next(&mut self) -> Option<u32> {
        Some(1)
    }

    #[track_caller]
    fn fold<B, F>(self, init: B, _: F) -> B
    where
        F: FnMut(B, u32) -> B,
    {
        let _borrow = self.0.borrow_mut();
        init
    }
}

/// An iterator whose own `try_fold` tracks its caller.
struct TrackedTryFold(Rc<RefCell<u8>>);

impl Iterator for TrackedTryFold {
    type Item = u32;

    fn next(&mut self) -> Option<u32> {
        Some(1)
    }

    #[track_caller]
    fn try_fold<B, F, R>(&mut self, init: B, _: F) -> R
    where
        F: FnMut(B, u32) -> R,
        R: Try<Output = B>,
    {
        let _borrow = self.0.borrow_mut();
        R::from_output(init)
    }
}

/// An iterator whose own `try_rfold` tracks its caller.
struct TrackedTryRfold(Rc<RefCell<u8>>);

impl Iterator for TrackedTryRfold {
    type Item = u32;

    fn next(&mut self) -> Option<u32> {
        None
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        (0, Some(0))
    }
}

impl DoubleEndedIterator for TrackedTryRfold {
    fn next_back(&mut self) -> Option<u32> {
        None
    }

    #[track_caller]
    fn try_rfold<B, F, R>(&mut self, init: B, _: F) -> R
    where
        F: FnMut(B, u32) -> R,
        R: Try<Output = B>,
    {
        let _borrow = self.0.borrow_mut();
        R::from_output(init)
    }
}

impl ExactSizeIterator for TrackedTryRfold {}

/// Records where `call` reaches the tracked method of the iterator `made` makes.
fn reached<T>(name: &str, made: fn(Rc<RefCell<u8>>) -> T, call: impl FnOnce(T)) -> io::Result<()> {
    record_caught(name, || {
        let cell = Rc::new(RefCell::new(0));
        let _borrow = cell.borrow_mut();
        call(made(Rc::clone(&cell)));
    })
}

pub(super) fn record_fold_sites() -> io::Result<()> {
    reached("iteratorCountFold", TrackedFold, |items| {
        let _answer = items.count();
    })?;
    reached("iteratorLastFold", TrackedFold, |items| {
        let _answer = items.last();
    })?;
    reached("iteratorForEachFold", TrackedFold, |items| {
        items.for_each(drop)
    })?;
    reached("iteratorPartitionFold", TrackedFold, |items| {
        let _answer: (Vec<u32>, Vec<u32>) = items.partition(|_| true);
    })?;
    reached("iteratorReduceFold", TrackedFold, |items| {
        let _answer = items.reduce(u32::wrapping_add);
    })?;
    reached("iteratorAdvanceByTryFold", TrackedTryFold, |mut items| {
        let _answer = items.advance_by(1);
    })?;
    reached("iteratorTryForEachTryFold", TrackedTryFold, |mut items| {
        let _answer = items.try_for_each(|_| Some(()));
    })?;
    reached("iteratorTryReduceTryFold", TrackedTryFold, |mut items| {
        let _answer = items.try_reduce(|left, right| Some(left.wrapping_add(right)));
    })?;
    reached("iteratorAllTryFold", TrackedTryFold, |mut items| {
        let _answer = items.all(|_| true);
    })?;
    reached("iteratorAnyTryFold", TrackedTryFold, |mut items| {
        let _answer = items.any(|_| false);
    })?;
    reached("iteratorFindTryFold", TrackedTryFold, |mut items| {
        let _answer = items.find(|_| false);
    })?;
    reached("iteratorFindMapTryFold", TrackedTryFold, |mut items| {
        let _answer = items.find_map(|value| value.checked_sub(1));
    })?;
    reached("iteratorTryFindTryFold", TrackedTryFold, |mut items| {
        let _answer = items.try_find(|_| Some(false));
    })?;
    reached("iteratorPositionTryFold", TrackedTryFold, |mut items| {
        let _answer = items.position(|_| false);
    })?;
    reached(
        "iteratorAdvanceBackByTryRfold",
        TrackedTryRfold,
        |mut items| {
            let _answer = items.advance_back_by(1);
        },
    )?;
    reached("iteratorRfindTryRfold", TrackedTryRfold, |mut items| {
        let _answer = items.rfind(|_| false);
    })?;
    reached("iteratorRpositionTryRfold", TrackedTryRfold, |mut items| {
        let _answer = items.rposition(|_| false);
    })?;
    Ok(())
}
