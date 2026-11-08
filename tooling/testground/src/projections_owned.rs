//! Covers: fixtures::projected_drops, fixtures::inherent_projection_drops.
//! Values of a projection, dropped by generic code that cannot know their type: iterator items
//! through a bound, a supertrait and an associated type's bound, a future's output, and what
//! standard impls select (`Deref::Target`, `ToOwned::Owned`, `Index::Output`,
//! `BuildHasher::Hasher`), as a panic unwinds too; and fields of a projection's type an inherent
//! impl assigns, replaces and clears.

use std::future::Future;
use std::hash::{BuildHasher, BuildHasherDefault, Hasher};
use std::ops::{Deref, Index};
use std::pin::pin;
use std::task::{Context, Poll, Waker};

#[derive(Clone, Default)]
struct Owned(u32);

impl Drop for Owned {
    fn drop(&mut self) {
        println!("drop owned {}", self.0);
    }
}

#[derive(Default)]
struct OwnedHasher(Owned);

impl Hasher for OwnedHasher {
    fn finish(&self) -> u64 {
        u64::from(self.0.0)
    }

    fn write(&mut self, _bytes: &[u8]) {}
}

fn block_on<F: Future>(future: F) -> F::Output {
    let mut future = pin!(future);
    let mut context = Context::from_waker(Waker::noop());
    loop {
        if let Poll::Ready(value) = future.as_mut().poll(&mut context) {
            return value;
        }
    }
}

async fn made(value: u32) -> Owned {
    Owned(value)
}

fn first_left<I: Iterator>(mut iterator: I) {
    let first = iterator.next();
    println!("has first {}", first.is_some());
}

fn output_left<F: Future>(future: F, panic_after: bool) {
    let _output = block_on(future);
    if panic_after {
        panic!("after the output");
    }
    println!("awaited");
}

fn deref_target_left<Value: Deref>(value: Value::Target, panic_first: bool)
where
    Value::Target: Sized,
{
    let _value = value;
    if panic_first {
        panic!("after the deref target");
    }
    println!("deref target left");
}

fn owned_left<Value: ToOwned>(value: Value::Owned) {
    println!("owned left");
    drop(value);
}

fn indexed_left<Value: Index<usize>>(value: Value::Output)
where
    Value::Output: Sized,
{
    println!("indexed output left");
    drop(value);
}

fn hasher_left<State: BuildHasher>(value: State::Hasher) {
    println!("hasher left");
    drop(value);
}

trait More: Iterator {}

impl<Iter: Iterator> More for Iter {}

fn through_iterator<Iter: Iterator>(iter: Iter, panic_first: bool) {
    for item in iter {
        println!("item");
        if panic_first {
            panic!("bound item");
        }
        drop(item);
    }
}

fn through_supertrait<Iter: More>(iter: Iter, panic_first: bool) {
    for item in iter {
        println!("super item");
        if panic_first {
            panic!("supertrait item");
        }
        drop(item);
    }
}

trait AssociatedSource {
    type Iter: Iterator;
    fn iter(self) -> Self::Iter;
}

impl AssociatedSource for Vec<Owned> {
    type Iter = std::vec::IntoIter<Owned>;

    fn iter(self) -> Self::Iter {
        self.into_iter()
    }
}

trait AssociatedMoreSource {
    type Iter: More;
    fn more(self) -> Self::Iter;
}

impl AssociatedMoreSource for Vec<Owned> {
    type Iter = std::vec::IntoIter<Owned>;

    fn more(self) -> Self::Iter {
        self.into_iter()
    }
}

fn through_associated<Source: AssociatedSource>(source: Source, panic_first: bool) {
    through_iterator(source.iter(), panic_first);
}

fn through_associated_supertrait<Source: AssociatedMoreSource>(source: Source, panic_first: bool) {
    through_iterator(source.more(), panic_first);
}

struct Holder<I: Iterator> {
    source: I,
    item: Option<I::Item>,
}

impl<I: Iterator> Holder<I> {
    fn step(&mut self) {
        self.item = self.source.next();
    }

    fn clear(&mut self) {
        self.item = None;
    }

    fn swapped(&mut self, replacement: I::Item) -> Option<I::Item> {
        self.item.replace(replacement)
    }
}

/// An inherent impl at a given type of what the projection is of.
impl<T> Holder<std::vec::IntoIter<T>> {
    fn drained(&mut self) {
        self.item = None;
        self.source = Vec::new().into_iter();
    }
}

struct Bare<T: IntoIterator> {
    iter: Option<T::IntoIter>,
}

impl<T: IntoIterator> Bare<T> {
    fn reset(&mut self) {
        self.iter = None;
    }
}

trait Source {
    type Out;
    fn out(&mut self) -> Option<Self::Out>;
}

struct Counter(u32);

impl Source for Counter {
    type Out = Owned;

    fn out(&mut self) -> Option<Owned> {
        self.0 = self.0.checked_sub(1)?;
        Some(Owned(20 + self.0))
    }
}

struct Pulled<S: Source> {
    source: S,
    last: Option<S::Out>,
}

impl<S: Source> Pulled<S> {
    fn pull(&mut self) {
        self.last = self.source.out();
    }
}

fn cleared<I: Iterator>(holder: &mut Holder<I>) {
    holder.step();
    println!("stepped");
    holder.clear();
    println!("cleared");
}

pub fn main() {
    through_iterator(vec![Owned(1), Owned(2)].into_iter(), false);
    first_left(vec![Owned(3), Owned(4)].into_iter());
    output_left(made(5), false);
    println!("kept {}", block_on(made(6)).0);
    through_supertrait(vec![Owned(8), Owned(9)].into_iter(), false);
    through_associated(vec![Owned(12), Owned(13)], false);
    through_associated_supertrait(vec![Owned(16), Owned(17)], false);
    deref_target_left::<Box<Owned>>(Owned(20), false);
    owned_left::<Owned>(Owned(21));
    indexed_left::<Vec<Owned>>(Owned(22));
    hasher_left::<BuildHasherDefault<OwnedHasher>>(OwnedHasher(Owned(23)));
    let mut holder = Holder {
        source: vec![Owned(31), Owned(32), Owned(33)].into_iter(),
        item: None,
    };
    holder.step();
    holder.step();
    holder.clear();
    println!("swapped {}", holder.swapped(Owned(39)).is_none());
    cleared(&mut holder);
    let mut bare: Bare<Vec<Owned>> = Bare {
        iter: Some(vec![Owned(34), Owned(35)].into_iter()),
    };
    bare.reset();
    let mut drained = Holder {
        source: vec![Owned(36), Owned(37)].into_iter(),
        item: None,
    };
    drained.step();
    drained.drained();
    let mut pulled = Pulled {
        source: Counter(3),
        last: None,
    };
    pulled.pull();
    pulled.pull();
    println!("pulled");
    println!("end");
}

pub fn panic_case_output() {
    output_left(made(7), true);
}

pub fn panic_case_supertrait_item() {
    through_supertrait(vec![Owned(10), Owned(11)].into_iter(), true);
}

pub fn panic_case_associated_item() {
    through_associated(vec![Owned(14), Owned(15)], true);
}

pub fn panic_case_associated_supertrait_item() {
    through_associated_supertrait(vec![Owned(18), Owned(19)], true);
}

pub fn panic_case_standard_projection() {
    deref_target_left::<Box<Owned>>(Owned(24), true);
}
