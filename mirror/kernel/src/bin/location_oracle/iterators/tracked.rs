//! The values the iterators cases hand the standard library: clones, callables and comparisons
//! that panic at their caller's location while a shared cell is borrowed, and iterators whose
//! arithmetic or count reaches the edge of a `usize`.

use std::cell::RefCell;
use std::rc::Rc;

pub(super) struct TrackedClone(pub(super) Rc<RefCell<u8>>);

impl Clone for TrackedClone {
    #[track_caller]
    fn clone(&self) -> Self {
        Self(Rc::new(self.0.as_ref().clone()))
    }
}

pub(super) struct TrackedCallable(pub(super) Rc<RefCell<u8>>);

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
pub(super) struct TrackedPredicate(pub(super) Rc<RefCell<u8>>);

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
pub(super) static UNITS: [(); 1] = [()];

/// An iterator whose clone, once it has no items left, clones the cell its clones share, which
/// panics at the caller's location while the cell is borrowed.
pub(super) struct TrackedIterator {
    pub(super) cell: Rc<RefCell<u8>>,
    pub(super) remaining: usize,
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

pub(super) struct TrackedComparison(pub(super) Rc<RefCell<u8>>);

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

/// An iterator whose own `advance_by` and `advance_back_by` track their caller and read the cell,
/// which the defaults of `nth` and `nth_back` call.
pub(super) struct TrackedAdvance(pub(super) Rc<RefCell<u8>>);

impl Iterator for TrackedAdvance {
    type Item = ();

    fn next(&mut self) -> Option<()> {
        None
    }

    #[track_caller]
    fn advance_by(&mut self, _: usize) -> Result<(), std::num::NonZero<usize>> {
        let _borrow = self.0.borrow_mut();
        Ok(())
    }
}

impl DoubleEndedIterator for TrackedAdvance {
    fn next_back(&mut self) -> Option<()> {
        None
    }

    #[track_caller]
    fn advance_back_by(&mut self, _: usize) -> Result<(), std::num::NonZero<usize>> {
        let _borrow = self.0.borrow_mut();
        Ok(())
    }
}

/// An iterator whose own methods other defaults reach first track their caller and read the
/// cell: `eq` of `ne`, `partial_cmp` of `lt` and its kin, `cmp_by` of `cmp`, `is_sorted_by` of
/// `is_sorted`, and `map` of the keyed ones.
pub(super) struct TrackedReached(pub(super) Rc<RefCell<u8>>);

impl Iterator for TrackedReached {
    type Item = u32;

    fn next(&mut self) -> Option<u32> {
        None
    }

    #[track_caller]
    fn eq<I>(self, _: I) -> bool
    where
        I: IntoIterator,
        u32: PartialEq<I::Item>,
    {
        let _borrow = self.0.borrow_mut();
        false
    }

    #[track_caller]
    fn partial_cmp<I>(self, _: I) -> Option<std::cmp::Ordering>
    where
        I: IntoIterator,
        u32: PartialOrd<I::Item>,
    {
        let _borrow = self.0.borrow_mut();
        None
    }

    #[track_caller]
    fn cmp_by<I, F>(self, _: I, _: F) -> std::cmp::Ordering
    where
        I: IntoIterator,
        F: FnMut(u32, I::Item) -> std::cmp::Ordering,
    {
        let _borrow = self.0.borrow_mut();
        std::cmp::Ordering::Equal
    }

    #[track_caller]
    fn is_sorted_by<F>(self, _: F) -> bool
    where
        F: FnMut(&u32, &u32) -> bool,
    {
        let _borrow = self.0.borrow_mut();
        false
    }

    #[track_caller]
    fn map<B, F>(self, _: F) -> std::iter::Map<Self, F>
    where
        F: FnMut(u32) -> B,
    {
        let _borrow = self.0.borrow_mut();
        std::process::abort()
    }
}

/// An iterator whose own `eq_by` and `partial_cmp_by`, which the defaults of `eq` and
/// `partial_cmp` reach, track their caller and read the cell.
pub(super) struct TrackedReachedBy(pub(super) Rc<RefCell<u8>>);

impl Iterator for TrackedReachedBy {
    type Item = u32;

    fn next(&mut self) -> Option<u32> {
        None
    }

    #[track_caller]
    fn eq_by<I, F>(self, _: I, _: F) -> bool
    where
        I: IntoIterator,
        F: FnMut(u32, I::Item) -> bool,
    {
        let _borrow = self.0.borrow_mut();
        false
    }

    #[track_caller]
    fn partial_cmp_by<I, F>(self, _: I, _: F) -> Option<std::cmp::Ordering>
    where
        I: IntoIterator,
        F: FnMut(u32, I::Item) -> Option<std::cmp::Ordering>,
    {
        let _borrow = self.0.borrow_mut();
        None
    }
}

pub(super) struct ArithmeticIterator(pub(super) bool);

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

pub(super) struct CountedIterator(pub(super) bool);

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

pub(super) fn tracked_iterator(cell: &Rc<RefCell<u8>>) -> TrackedIterator {
    TrackedIterator {
        cell: Rc::clone(cell),
        remaining: 0,
    }
}

pub(super) fn arithmetic_enumerate() -> std::iter::Enumerate<ArithmeticIterator> {
    let mut iterator = ArithmeticIterator(false).enumerate();
    let _advanced = iterator.advance_by(usize::MAX);
    iterator
}
