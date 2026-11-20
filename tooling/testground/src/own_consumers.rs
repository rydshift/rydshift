//! Covers: fixtures::tracked_consumers.
//!
//! An iterator's own `reduce`, `all`, `any`, `find`, `rfind`, `len` and `size_hint` that track
//! their caller, which the standard library's defaults reach through a bound: each panics where
//! the default calls it.

/// Yields the one item it holds; its own `reduce` and `all` panic where they are called.
pub struct Consumers(pub Option<u32>);

impl Iterator for Consumers {
    type Item = u32;

    fn next(&mut self) -> Option<u32> {
        self.0.take()
    }

    #[track_caller]
    #[expect(
        clippy::panic,
        reason = "the fixture panics where a default calls its own `reduce`"
    )]
    fn reduce<F: FnMut(u32, u32) -> u32>(self, _f: F) -> Option<u32> {
        panic!("reduced");
    }

    #[track_caller]
    #[expect(
        clippy::panic,
        reason = "the fixture panics where a default calls its own `all`"
    )]
    fn all<F: FnMut(u32) -> bool>(&mut self, _f: F) -> bool {
        panic!("all of it");
    }
}

/// Yields the one item it holds; its own `any` panics where it is called.
pub struct Anything(pub Option<u32>);

impl Iterator for Anything {
    type Item = u32;

    fn next(&mut self) -> Option<u32> {
        self.0.take()
    }

    #[track_caller]
    #[expect(
        clippy::panic,
        reason = "the fixture panics where a default calls its own `any`"
    )]
    fn any<F: FnMut(u32) -> bool>(&mut self, _f: F) -> bool {
        panic!("any of it");
    }
}

/// Exact-size and empty; its own `size_hint` panics where it is called.
pub struct Hinted;

impl Iterator for Hinted {
    type Item = u32;

    fn next(&mut self) -> Option<u32> {
        None
    }

    #[track_caller]
    #[expect(
        clippy::panic,
        reason = "the fixture panics where a default calls its own `size_hint`"
    )]
    fn size_hint(&self) -> (usize, Option<usize>) {
        panic!("hinted");
    }
}

impl ExactSizeIterator for Hinted {}

/// Exact-size and empty from either end; its own `len` panics where it is called.
pub struct Measured;

impl Iterator for Measured {
    type Item = u32;

    fn next(&mut self) -> Option<u32> {
        None
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        (0, Some(0))
    }
}

impl DoubleEndedIterator for Measured {
    fn next_back(&mut self) -> Option<u32> {
        None
    }
}

impl ExactSizeIterator for Measured {
    #[track_caller]
    #[expect(
        clippy::panic,
        reason = "the fixture panics where a default calls its own `len`"
    )]
    fn len(&self) -> usize {
        panic!("measured");
    }
}

/// The items of a slice, whose own `find` or `rfind` panics where it is called, as `tracked`
/// says.
pub struct Finds<'a> {
    pub items: std::slice::IterMut<'a, u32>,
    pub tracked: Tracked,
}

/// Which of `find` and `rfind` panics.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Tracked {
    Find,
    Rfind,
}

impl<'a> Iterator for Finds<'a> {
    type Item = &'a mut u32;

    fn next(&mut self) -> Option<&'a mut u32> {
        self.items.next()
    }

    #[track_caller]
    #[expect(
        clippy::panic,
        reason = "the fixture panics where a default calls its own `find`"
    )]
    fn find<P: FnMut(&&'a mut u32) -> bool>(&mut self, _predicate: P) -> Option<&'a mut u32> {
        if self.tracked == Tracked::Find {
            panic!("found");
        }
        self.items.next()
    }
}

impl<'a> DoubleEndedIterator for Finds<'a> {
    fn next_back(&mut self) -> Option<&'a mut u32> {
        self.items.next_back()
    }

    #[track_caller]
    #[expect(
        clippy::panic,
        reason = "the fixture panics where a default calls its own `rfind`"
    )]
    fn rfind<P: FnMut(&&'a mut u32) -> bool>(&mut self, _predicate: P) -> Option<&'a mut u32> {
        panic!("found from the back");
    }
}

fn largest<I: Iterator<Item = u32>>(items: I) -> Option<u32> {
    items.max()
}

fn smallest<I: Iterator<Item = u32>>(items: I) -> Option<u32> {
    items.min()
}

fn largest_by<I: Iterator<Item = u32>>(items: I) -> Option<u32> {
    items.max_by(u32::cmp)
}

fn smallest_by<I: Iterator<Item = u32>>(items: I) -> Option<u32> {
    items.min_by(u32::cmp)
}

fn sorted<I: Iterator<Item = u32>>(items: I) -> bool {
    items.is_sorted_by(|left, right| left <= right)
}

fn last_position<I: DoubleEndedIterator<Item = u32> + ExactSizeIterator>(
    mut items: I,
) -> Option<usize> {
    items.rposition(|value| value > 0)
}

fn length<I: ExactSizeIterator>(items: I) -> usize {
    items.len()
}

fn empty<I: ExactSizeIterator>(items: I) -> bool {
    items.is_empty()
}

fn partitioned<I: Iterator<Item = u32>>(items: I) -> bool {
    items.is_partitioned(|value| value > 1)
}

fn in_place<'a, I: DoubleEndedIterator<Item = &'a mut u32>>(items: I) -> usize {
    items.partition_in_place(|value| *value > 1)
}

pub fn panic_case_max_reaches_reduce() {
    let _largest = largest(Consumers(Some(1)));
}

pub fn panic_case_min_reaches_reduce() {
    let _smallest = smallest(Consumers(Some(1)));
}

pub fn panic_case_max_by_reaches_reduce() {
    let _largest = largest_by(Consumers(Some(1)));
}

pub fn panic_case_min_by_reaches_reduce() {
    let _smallest = smallest_by(Consumers(Some(1)));
}

pub fn panic_case_is_sorted_by_reaches_all() {
    let _sorted = sorted(Consumers(Some(1)));
}

pub fn panic_case_rposition_reaches_len() {
    let _position = last_position(Measured);
}

pub fn panic_case_len_reaches_size_hint() {
    let _length = length(Hinted);
}

pub fn panic_case_is_empty_reaches_len() {
    let _empty = empty(Measured);
}

pub fn panic_case_is_partitioned_reaches_all() {
    let _partitioned = partitioned(Consumers(Some(1)));
}

pub fn panic_case_is_partitioned_reaches_any() {
    let _partitioned = partitioned(Anything(Some(1)));
}

pub fn panic_case_partition_in_place_reaches_find() {
    let mut held = [1_u32, 2];
    let _count = in_place(Finds {
        items: held.iter_mut(),
        tracked: Tracked::Find,
    });
}

pub fn panic_case_partition_in_place_reaches_rfind() {
    let mut held = [1_u32, 2];
    let _count = in_place(Finds {
        items: held.iter_mut(),
        tracked: Tracked::Rfind,
    });
}

pub fn main() {
    let mut items = Consumers(Some(3));
    println!("next {:?} {:?}", items.next(), items.next());
    let mut held = [3_u32, 1, 4, 1, 5];
    println!(
        "partitioned {}",
        [4_u32, 5, 1].into_iter().is_partitioned(|value| value > 2)
    );
    println!(
        "in place {}",
        held.iter_mut().partition_in_place(|value| *value > 2)
    );
    println!("held {held:?}");
    println!(
        "empty {} {}",
        [1_u32].iter().is_empty(),
        std::iter::empty::<u32>().is_empty()
    );
}
