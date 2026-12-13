//! Where the library's defaults call another method of an impl's own.

use std::cell::RefCell;
use std::io;
use std::rc::Rc;

use super::record_caught;
use super::tracked::{TrackedReached, TrackedReachedBy};

/// Where a default calls an impl's own method it reaches, which reports there where it tracks
/// its caller: each with the cell it reads borrowed.
pub(super) fn record_reached_sites() -> io::Result<()> {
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
