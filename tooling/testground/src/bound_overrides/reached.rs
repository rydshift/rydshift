//! What the defaults of `nth`, `nth_back`, `ne`, `lt` and its kin, `cmp`, `is_sorted` and the
//! keyed methods reach of an impl's own, through a bound, and an own method that tracks its
//! caller where a default reaches it.

use std::cmp::Ordering;
use std::num::NonZero;

/// Writes only the methods other methods' defaults reach: `nth` reaches its `advance_by`, `ne`
/// its `eq_by` through `eq`, `lt` and its kin its `partial_cmp_by` through `partial_cmp`, `cmp`
/// its `cmp_by`, and `is_sorted` its `is_sorted_by`.
pub struct Reached(pub u32);

impl Iterator for Reached {
    type Item = u32;

    fn next(&mut self) -> Option<u32> {
        let left = self.0.checked_sub(1)?;
        self.0 = left;
        Some(left)
    }

    fn advance_by(&mut self, n: usize) -> Result<(), NonZero<usize>> {
        println!("own advance_by {n}");
        self.0 = self.0.saturating_sub(u32::try_from(n).unwrap_or(u32::MAX));
        Ok(())
    }

    fn eq_by<I, F>(self, other: I, mut eq: F) -> bool
    where
        I: IntoIterator,
        F: FnMut(u32, I::Item) -> bool,
    {
        println!("own eq_by");
        other
            .into_iter()
            .next()
            .is_some_and(|first| eq(self.0, first))
    }

    fn partial_cmp_by<I, F>(self, other: I, mut partial_cmp: F) -> Option<Ordering>
    where
        I: IntoIterator,
        F: FnMut(u32, I::Item) -> Option<Ordering>,
    {
        println!("own partial_cmp_by");
        other
            .into_iter()
            .next()
            .and_then(|first| partial_cmp(self.0, first))
    }

    fn cmp_by<I, F>(self, other: I, mut cmp: F) -> Ordering
    where
        I: IntoIterator,
        F: FnMut(u32, I::Item) -> Ordering,
    {
        println!("own cmp_by");
        other
            .into_iter()
            .next()
            .map_or(Ordering::Greater, |first| cmp(self.0, first))
    }

    fn is_sorted_by<F>(self, mut compare: F) -> bool
    where
        F: FnMut(&u32, &u32) -> bool,
    {
        println!("own is_sorted_by {}", compare(&1, &2));
        true
    }
}

/// Writes `advance_back_by`, which `nth_back`'s default reaches, and its own `rfind`.
impl DoubleEndedIterator for Reached {
    fn next_back(&mut self) -> Option<u32> {
        self.next()
    }

    fn advance_back_by(&mut self, n: usize) -> Result<(), NonZero<usize>> {
        println!("own advance_back_by {n}");
        self.0 = self.0.saturating_sub(u32::try_from(n).unwrap_or(u32::MAX));
        Ok(())
    }

    fn rfind<P: FnMut(&u32) -> bool>(&mut self, mut predicate: P) -> Option<u32> {
        println!("own rfind {}", predicate(&self.0));
        None
    }
}

/// Each double-ended method whose default reaches another, or that an impl writes, through a
/// bound.
pub(super) fn reached_back<I: DoubleEndedIterator<Item = u32>>(make: impl Fn() -> I) {
    println!("nth_back {:?}", make().nth_back(1));
    println!("rfind {:?}", make().rfind(|value| *value > 1));
}

/// Writes its own `advance_by`, `eq` and `map`, which track their caller and panic: the defaults
/// of `nth`, `ne` and `max_by_key` call them in the standard library, which is where they report.
pub struct Tracked;

impl Iterator for Tracked {
    type Item = u32;

    fn next(&mut self) -> Option<u32> {
        None
    }

    #[track_caller]
    #[expect(
        clippy::panic,
        reason = "the fixture panics where `nth`'s default calls it"
    )]
    fn advance_by(&mut self, n: usize) -> Result<(), NonZero<usize>> {
        panic!("advanced by {n}");
    }

    #[track_caller]
    #[expect(
        clippy::panic,
        reason = "the fixture panics where `ne`'s default calls it"
    )]
    fn eq<I>(self, _other: I) -> bool
    where
        I: IntoIterator,
        u32: PartialEq<I::Item>,
    {
        panic!("compared");
    }

    #[track_caller]
    #[expect(
        clippy::panic,
        reason = "the fixture panics where `max_by_key`'s default calls it"
    )]
    fn map<B, F: FnMut(u32) -> B>(self, _f: F) -> std::iter::Map<Self, F> {
        panic!("mapped");
    }
}

impl DoubleEndedIterator for Tracked {
    fn next_back(&mut self) -> Option<u32> {
        None
    }

    #[track_caller]
    #[expect(
        clippy::panic,
        reason = "the fixture panics where `nth_back`'s default calls it"
    )]
    fn advance_back_by(&mut self, n: usize) -> Result<(), NonZero<usize>> {
        panic!("advanced back by {n}");
    }
}

pub(super) fn advanced<I: Iterator>(mut items: I) -> Option<I::Item> {
    items.nth(1)
}

pub(super) fn advanced_back<I: DoubleEndedIterator>(mut items: I) -> Option<I::Item> {
    items.nth_back(1)
}

pub(super) fn unequal<I: Iterator<Item = u32>>(items: I) -> bool {
    items.ne([1_u32])
}

pub(super) fn keyed<I: Iterator<Item = u32>>(items: I) -> Option<u32> {
    items.max_by_key(|value| *value)
}

/// Each method whose default reaches another, through a bound.
pub(super) fn reached<I: Iterator<Item = u32>>(make: impl Fn() -> I) {
    println!("nth {:?}", make().nth(1));
    println!("ne {}", make().ne(vec![3_u32]));
    println!(
        "lt {} le {} gt {} ge {}",
        make().lt(vec![3_u32]),
        make().le(vec![3_u32]),
        make().gt(vec![3_u32]),
        make().ge(vec![3_u32])
    );
    println!("partial_cmp {:?}", make().partial_cmp(vec![2_u32]));
    println!("cmp {:?}", make().cmp(vec![2_u32]));
    println!("eq {}", make().eq(vec![3_u32]));
    println!("is_sorted {}", make().is_sorted());
}
