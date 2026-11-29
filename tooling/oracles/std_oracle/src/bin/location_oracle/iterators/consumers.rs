//! Where the library's defaults call an iterator's own `reduce`, `all`, `any`, `find`, `rfind`,
//! `len` and `size_hint`: each iterator here tracks its caller in one of them, which panics on a
//! borrow its caller holds.

use std::cell::RefCell;
use std::io;
use std::rc::Rc;

use super::record_caught;

/// An iterator of one item whose own `reduce` tracks its caller.
struct TrackedReduce(Rc<RefCell<u8>>);

impl Iterator for TrackedReduce {
    type Item = u32;

    fn next(&mut self) -> Option<u32> {
        None
    }

    #[track_caller]
    fn reduce<F>(self, _: F) -> Option<u32>
    where
        F: FnMut(u32, u32) -> u32,
    {
        let _borrow = self.0.borrow_mut();
        None
    }
}

/// An iterator of one item whose own `all` and `any` track their caller, each where `tracked`
/// says.
struct TrackedPredicates {
    cell: Rc<RefCell<u8>>,
    item: Option<u32>,
    tracked: Tracked,
}

#[derive(Clone, Copy, PartialEq)]
enum Tracked {
    All,
    Any,
}

impl Iterator for TrackedPredicates {
    type Item = u32;

    fn next(&mut self) -> Option<u32> {
        self.item.take()
    }

    #[track_caller]
    fn all<F>(&mut self, mut predicate: F) -> bool
    where
        F: FnMut(u32) -> bool,
    {
        if self.tracked == Tracked::All {
            let _borrow = self.cell.borrow_mut();
        }
        self.item.take().is_none_or(&mut predicate)
    }

    #[track_caller]
    fn any<F>(&mut self, _: F) -> bool
    where
        F: FnMut(u32) -> bool,
    {
        let _borrow = self.cell.borrow_mut();
        false
    }
}

/// An exact-size iterator whose own `len` tracks its caller.
struct TrackedLength(Rc<RefCell<u8>>);

impl Iterator for TrackedLength {
    type Item = u32;

    fn next(&mut self) -> Option<u32> {
        None
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        (0, Some(0))
    }
}

impl DoubleEndedIterator for TrackedLength {
    fn next_back(&mut self) -> Option<u32> {
        None
    }
}

impl ExactSizeIterator for TrackedLength {
    #[track_caller]
    fn len(&self) -> usize {
        let _borrow = self.0.borrow_mut();
        0
    }
}

/// An exact-size iterator whose own `size_hint` tracks its caller, which the default `len` reads.
struct TrackedHint(Rc<RefCell<u8>>);

impl Iterator for TrackedHint {
    type Item = u32;

    fn next(&mut self) -> Option<u32> {
        None
    }

    #[track_caller]
    fn size_hint(&self) -> (usize, Option<usize>) {
        let _borrow = self.0.borrow_mut();
        (0, Some(0))
    }
}

impl ExactSizeIterator for TrackedHint {}

/// Mutable items whose own `find` or `rfind` tracks its caller: `find` gives the first item,
/// which `partition_in_place` swaps with what `rfind` gives.
struct TrackedFinds<'a> {
    cell: Rc<RefCell<u8>>,
    items: std::slice::IterMut<'a, u32>,
    find: bool,
}

impl<'a> Iterator for TrackedFinds<'a> {
    type Item = &'a mut u32;

    fn next(&mut self) -> Option<&'a mut u32> {
        self.items.next()
    }

    #[track_caller]
    fn find<P>(&mut self, _: P) -> Option<&'a mut u32>
    where
        P: FnMut(&&'a mut u32) -> bool,
    {
        if self.find {
            let _borrow = self.cell.borrow_mut();
        }
        self.items.next()
    }
}

impl<'a> DoubleEndedIterator for TrackedFinds<'a> {
    fn next_back(&mut self) -> Option<&'a mut u32> {
        self.items.next_back()
    }

    #[track_caller]
    fn rfind<P>(&mut self, _: P) -> Option<&'a mut u32>
    where
        P: FnMut(&Self::Item) -> bool,
    {
        let _borrow = self.cell.borrow_mut();
        None
    }
}

/// Records where `call` reaches the tracked method of what `made` makes of the held cell.
fn reached<T>(
    name: &str,
    made: impl FnOnce(Rc<RefCell<u8>>) -> T,
    call: impl FnOnce(T),
) -> io::Result<()> {
    record_caught(name, || {
        let cell = Rc::new(RefCell::new(0));
        let _borrow = cell.borrow_mut();
        call(made(Rc::clone(&cell)));
    })
}

fn predicates(tracked: Tracked) -> impl FnOnce(Rc<RefCell<u8>>) -> TrackedPredicates {
    move |cell| TrackedPredicates {
        cell,
        item: Some(1),
        tracked,
    }
}

pub(super) fn record_consumer_sites() -> io::Result<()> {
    reached("iteratorMaxReduce", TrackedReduce, |items| {
        let _answer = items.max();
    })?;
    reached("iteratorMinReduce", TrackedReduce, |items| {
        let _answer = items.min();
    })?;
    reached("iteratorMaxByReduce", TrackedReduce, |items| {
        let _answer = items.max_by(u32::cmp);
    })?;
    reached("iteratorMinByReduce", TrackedReduce, |items| {
        let _answer = items.min_by(u32::cmp);
    })?;
    reached("iteratorIsSortedByAll", predicates(Tracked::All), |items| {
        let _answer = items.is_sorted_by(|left, right| left <= right);
    })?;
    reached(
        "iteratorIsPartitionedAll",
        predicates(Tracked::All),
        |items| {
            let _answer = items.is_partitioned(|value| value > 0);
        },
    )?;
    reached(
        "iteratorIsPartitionedAny",
        predicates(Tracked::Any),
        |items| {
            let _answer = items.is_partitioned(|value| value > 1);
        },
    )?;
    reached("iteratorRpositionLen", TrackedLength, |mut items| {
        let _answer = items.rposition(|value| value > 0);
    })?;
    reached("iteratorLenSizeHint", TrackedHint, |items| {
        let _answer = items.len();
    })?;
    reached("iteratorIsEmptyLen", TrackedLength, |items| {
        let _answer = items.is_empty();
    })?;
    let mut held = [2_u32, 1];
    reached(
        "iteratorPartitionInPlaceFind",
        |cell| TrackedFinds {
            cell,
            items: held.iter_mut(),
            find: true,
        },
        |items| {
            let _answer = items.partition_in_place(|value| *value > 1);
        },
    )?;
    let mut held = [2_u32, 1];
    reached(
        "iteratorPartitionInPlaceRfind",
        |cell| TrackedFinds {
            cell,
            items: held.iter_mut(),
            find: false,
        },
        |items| {
            let _answer = items.partition_in_place(|value| *value > 1);
        },
    )?;
    Ok(())
}
