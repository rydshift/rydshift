//! Where the standard library calls an impl of the program's that gathers an iterator, which
//! reports that call where it tracks its caller: `collect`'s of `from_iter`, `sum`'s of
//! `Sum::sum`, `product`'s of `Product::product`, and each call of an `Extend` method that
//! `partition`, a tuple's impls and `extend_one`'s default make.

use std::hint::black_box;
use std::io;

use super::super::record_caught;

/// A collection whose `FromIterator` tracks its caller and panics.
struct TrackedCollection;

impl FromIterator<()> for TrackedCollection {
    #[track_caller]
    fn from_iter<I: IntoIterator<Item = ()>>(_items: I) -> Self {
        assert!(black_box(false), "location oracle probe");
        Self
    }
}

/// A total whose `Sum` and `Product` track their caller and panic.
struct TrackedTotal;

impl std::iter::Sum<()> for TrackedTotal {
    #[track_caller]
    fn sum<I: Iterator<Item = ()>>(_items: I) -> Self {
        assert!(black_box(false), "location oracle probe");
        Self
    }
}

impl std::iter::Product<()> for TrackedTotal {
    #[track_caller]
    fn product<I: Iterator<Item = ()>>(_items: I) -> Self {
        assert!(black_box(false), "location oracle probe");
        Self
    }
}

/// A collection whose `Extend` methods each track their caller and panic: one whose `extend`
/// alone does, and one whose `extend_one` and `extend_reserve` do.
#[derive(Default)]
struct TrackedExtend;

impl Extend<()> for TrackedExtend {
    #[track_caller]
    fn extend<I: IntoIterator<Item = ()>>(&mut self, _items: I) {
        assert!(black_box(false), "location oracle probe");
    }
}

#[derive(Default)]
struct TrackedExtendOne;

impl Extend<()> for TrackedExtendOne {
    fn extend<I: IntoIterator<Item = ()>>(&mut self, _items: I) {}

    #[track_caller]
    fn extend_one(&mut self, _item: ()) {
        assert!(black_box(false), "location oracle probe");
    }

    #[track_caller]
    fn extend_reserve(&mut self, _additional: usize) {
        assert!(black_box(false), "location oracle probe");
    }
}

/// A collection whose `extend_one` alone tracks its caller and panics, which a tuple's `extend`
/// of a `TrustedLen` iterator reaches through `extend_one_unchecked`'s default.
#[derive(Default)]
struct TrackedExtendOneOnly;

impl Extend<()> for TrackedExtendOneOnly {
    fn extend<I: IntoIterator<Item = ()>>(&mut self, _items: I) {}

    #[track_caller]
    fn extend_one(&mut self, _item: ()) {
        assert!(black_box(false), "location oracle probe");
    }
}

/// An iterator of one `()` whose hint says nothing of its length, so a tuple's `extend` reserves
/// nothing and goes on to each item's `extend_one`.
fn unhinted() -> impl Iterator<Item = ((), ())> {
    std::iter::once(((), ())).filter(|_| true)
}

pub(super) fn record_extension_sites() -> io::Result<()> {
    record_caught("extendOneExtend", || {
        TrackedExtend.extend_one(());
    })?;
    record_caught("partitionExtendOneLeft", || {
        let _parts: (TrackedExtendOne, TrackedExtendOne) = std::iter::once(()).partition(|_| true);
    })?;
    record_caught("partitionExtendOneRight", || {
        let _parts: (TrackedExtendOne, TrackedExtendOne) = std::iter::once(()).partition(|_| false);
    })?;
    record_caught("tupleExtendOne", || {
        let mut pair = (TrackedExtendOne, TrackedExtendOne);
        pair.extend(unhinted());
    })?;
    record_caught("extendOneUncheckedExtendOne", || {
        let mut pair = (TrackedExtendOneOnly, TrackedExtendOneOnly);
        pair.extend([((), ())]);
    })?;
    record_caught("tupleExtendReserve", || {
        let mut pair = (TrackedExtendOne, TrackedExtendOne);
        pair.extend([((), ())]);
    })?;
    record_caught("singleExtendExtend", || {
        let mut single = (TrackedExtend,);
        single.extend([((),)]);
    })?;
    record_caught("singleExtendOne", || {
        let mut single = (TrackedExtendOne,);
        single.extend_one(((),));
    })?;
    record_caught("singleExtendReserve", || {
        let mut single = (TrackedExtendOne,);
        single.extend_reserve(1);
    })?;
    record_caught("singleFromIterExtend", || {
        let _single: (TrackedExtend,) = std::iter::once(((),)).collect();
    })
}

pub(super) fn record_collected_sites() -> io::Result<()> {
    record_caught("collectFromIter", || {
        let _collected = std::iter::once(()).collect::<TrackedCollection>();
    })?;
    record_caught("sumSum", || {
        let _total = std::iter::once(()).sum::<TrackedTotal>();
    })?;
    record_caught("productProduct", || {
        let _total = std::iter::once(()).product::<TrackedTotal>();
    })
}
