//! Covers: fixtures::tracked_folds.
//!
//! An iterator's own `fold`, `try_fold` and `try_rfold` that track their caller, which the
//! standard library's defaults reach through a bound: each panics where the default calls it.

use std::ops::Try;

/// Yields the one item it holds; its own folds panic where they are called.
pub struct Folds(pub Option<u32>);

impl Iterator for Folds {
    type Item = u32;

    fn next(&mut self) -> Option<u32> {
        self.0.take()
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        let held = usize::from(self.0.is_some());
        (held, Some(held))
    }

    #[track_caller]
    #[expect(
        clippy::panic,
        reason = "the fixture panics where a default calls its own `fold`"
    )]
    fn fold<B, F: FnMut(B, u32) -> B>(self, _init: B, _f: F) -> B {
        panic!("folded");
    }

    #[track_caller]
    #[expect(
        clippy::panic,
        reason = "the fixture panics where a default calls its own `try_fold`"
    )]
    fn try_fold<B, F, R>(&mut self, _init: B, _f: F) -> R
    where
        F: FnMut(B, u32) -> R,
        R: Try<Output = B>,
    {
        panic!("tried a fold");
    }
}

impl DoubleEndedIterator for Folds {
    fn next_back(&mut self) -> Option<u32> {
        self.0.take()
    }

    #[track_caller]
    #[expect(
        clippy::panic,
        reason = "the fixture panics where a default calls its own `try_rfold`"
    )]
    fn try_rfold<B, F, R>(&mut self, _init: B, _f: F) -> R
    where
        F: FnMut(B, u32) -> R,
        R: Try<Output = B>,
    {
        panic!("tried a fold from the back");
    }
}

impl ExactSizeIterator for Folds {}

fn counted<I: Iterator>(items: I) -> usize {
    items.count()
}

fn last<I: Iterator>(items: I) -> Option<I::Item> {
    items.last()
}

fn visited<I: Iterator<Item = u32>>(items: I) {
    items.for_each(|value| println!("visited {value}"));
}

fn parted<I: Iterator<Item = u32>>(items: I) -> (Vec<u32>, Vec<u32>) {
    items.partition(|value| *value > 1)
}

fn reduced<I: Iterator<Item = u32>>(items: I) -> Option<u32> {
    items.reduce(u32::wrapping_add)
}

fn advanced<I: Iterator>(mut items: I) -> Option<I::Item> {
    items.nth(1)
}

fn tried<I: Iterator<Item = u32>>(mut items: I) -> Option<()> {
    items.try_for_each(|_| Some(()))
}

fn try_reduced<I: Iterator<Item = u32>>(mut items: I) -> Option<Option<u32>> {
    items.try_reduce(|left, right| left.checked_add(right))
}

fn all<I: Iterator<Item = u32>>(mut items: I) -> bool {
    items.all(|value| value > 0)
}

fn any<I: Iterator<Item = u32>>(mut items: I) -> bool {
    items.any(|value| value > 0)
}

fn found<I: Iterator<Item = u32>>(mut items: I) -> Option<u32> {
    items.find(|value| *value > 0)
}

fn found_map<I: Iterator<Item = u32>>(mut items: I) -> Option<u32> {
    items.find_map(|value| value.checked_sub(1))
}

fn try_found<I: Iterator<Item = u32>>(mut items: I) -> Option<Option<u32>> {
    items.try_find(|value| Some(*value > 0))
}

fn positioned<I: Iterator<Item = u32>>(mut items: I) -> Option<usize> {
    items.position(|value| value > 0)
}

fn advanced_back<I: DoubleEndedIterator>(mut items: I) -> Option<I::Item> {
    items.nth_back(1)
}

fn found_back<I: DoubleEndedIterator<Item = u32>>(mut items: I) -> Option<u32> {
    items.rfind(|value| *value > 0)
}

fn positioned_back<I: DoubleEndedIterator<Item = u32> + ExactSizeIterator>(
    mut items: I,
) -> Option<usize> {
    items.rposition(|value| value > 0)
}

pub fn panic_case_count_reaches_fold() {
    let _count = counted(Folds(Some(1)));
}

pub fn panic_case_last_reaches_fold() {
    let _last = last(Folds(Some(1)));
}

pub fn panic_case_for_each_reaches_fold() {
    visited(Folds(Some(1)));
}

pub fn panic_case_partition_reaches_fold() {
    let _parts = parted(Folds(Some(1)));
}

pub fn panic_case_reduce_reaches_fold() {
    let _reduced = reduced(Folds(Some(1)));
}

pub fn panic_case_nth_reaches_try_fold() {
    let _item = advanced(Folds(Some(1)));
}

pub fn panic_case_try_for_each_reaches_try_fold() {
    let _tried = tried(Folds(Some(1)));
}

pub fn panic_case_try_reduce_reaches_try_fold() {
    let _reduced = try_reduced(Folds(Some(1)));
}

pub fn panic_case_all_reaches_try_fold() {
    let _all = all(Folds(Some(1)));
}

pub fn panic_case_any_reaches_try_fold() {
    let _any = any(Folds(Some(1)));
}

pub fn panic_case_find_reaches_try_fold() {
    let _found = found(Folds(Some(1)));
}

pub fn panic_case_find_map_reaches_try_fold() {
    let _found = found_map(Folds(Some(1)));
}

pub fn panic_case_try_find_reaches_try_fold() {
    let _found = try_found(Folds(Some(1)));
}

pub fn panic_case_position_reaches_try_fold() {
    let _position = positioned(Folds(Some(1)));
}

pub fn panic_case_nth_back_reaches_try_rfold() {
    let _item = advanced_back(Folds(Some(1)));
}

pub fn panic_case_rfind_reaches_try_rfold() {
    let _found = found_back(Folds(Some(1)));
}

pub fn panic_case_rposition_reaches_try_rfold() {
    let _position = positioned_back(Folds(Some(1)));
}

pub fn main() {
    let mut items = Folds(Some(3));
    println!("next {:?} {:?}", items.next(), items.next());
    println!("hint {:?}", Folds(Some(3)).size_hint());
}
