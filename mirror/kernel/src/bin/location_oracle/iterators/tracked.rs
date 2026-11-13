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
