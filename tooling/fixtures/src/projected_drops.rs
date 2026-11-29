//! What a bound by a standard trait gives, dropped by generic code that cannot know its type:
//! iterator items, a future's output, and associated types selected by standard impls, as a
//! panic unwinds too.

use std::future::Future;
use std::hash::{BuildHasher, BuildHasherDefault, Hasher};
use std::ops::{Deref, Index};
use std::pin::pin;
use std::task::{Context, Poll, Waker};

#[derive(Default)]
struct Noisy(u32);

impl Drop for Noisy {
    fn drop(&mut self) {
        println!("drop {}", self.0);
    }
}

impl Clone for Noisy {
    fn clone(&self) -> Self {
        Self(self.0)
    }
}

#[derive(Default)]
struct NoisyHasher(Noisy);

impl Hasher for NoisyHasher {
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

fn count<I: Iterator>(iterator: I) -> usize {
    let mut seen = 0;
    for _item in iterator {
        seen += 1;
        println!("seen {seen}");
    }
    seen
}

fn first_left<I: Iterator>(mut iterator: I) {
    let first = iterator.next();
    println!("has first {}", first.is_some());
}

fn awaited_then_left<F: Future>(future: F) {
    let _output = block_on(future);
    println!("awaited");
}

fn left_while_panicking<F: Future>(future: F) {
    let _output = block_on(future);
    panic!("after the output");
}

fn deref_target_left<Value: Deref>(value: Value::Target)
where
    Value::Target: Sized,
{
    println!("deref target left");
    drop(value);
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

fn deref_target_while_panicking<Value: Deref>(value: Value::Target)
where
    Value::Target: Sized,
{
    let _value = value;
    panic!("after the deref target");
}

async fn made(value: u32) -> Noisy {
    Noisy(value)
}

trait More: Iterator {}

impl<Iter: Iterator> More for Iter {}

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

impl AssociatedSource for Vec<Noisy> {
    type Iter = std::vec::IntoIter<Noisy>;

    fn iter(self) -> Self::Iter {
        self.into_iter()
    }
}

fn through_iterator<Iter: Iterator>(iter: Iter, panic_first: bool) {
    for item in iter {
        println!("associated item");
        if panic_first {
            panic!("associated-bound item");
        }
        drop(item);
    }
}

fn through_associated<Source: AssociatedSource>(source: Source, panic_first: bool) {
    through_iterator(source.iter(), panic_first);
}

trait AssociatedMoreSource {
    type Iter: More;
    fn more(self) -> Self::Iter;
}

impl AssociatedMoreSource for Vec<Noisy> {
    type Iter = std::vec::IntoIter<Noisy>;

    fn more(self) -> Self::Iter {
        self.into_iter()
    }
}

fn through_associated_supertrait<Source: AssociatedMoreSource>(source: Source, panic_first: bool) {
    through_iterator(source.more(), panic_first);
}

pub fn main() {
    println!("counted {}", count(vec![Noisy(1), Noisy(2)].into_iter()));
    first_left(vec![Noisy(3), Noisy(4)].into_iter());
    awaited_then_left(made(5));
    let kept = block_on(made(6));
    println!("kept {}", kept.0);
    through_supertrait(vec![Noisy(8), Noisy(9)].into_iter(), false);
    through_associated(vec![Noisy(12), Noisy(13)], false);
    through_associated_supertrait(vec![Noisy(16), Noisy(17)], false);
    deref_target_left::<Box<Noisy>>(Noisy(20));
    owned_left::<Noisy>(Noisy(21));
    indexed_left::<Vec<Noisy>>(Noisy(22));
    hasher_left::<BuildHasherDefault<NoisyHasher>>(NoisyHasher(Noisy(23)));
    println!("end");
}

pub fn panic_case_output_dropped_as_it_unwinds() {
    left_while_panicking(made(7));
}

pub fn panic_case_supertrait_item_dropped_as_it_unwinds() {
    through_supertrait(vec![Noisy(10), Noisy(11)].into_iter(), true);
}

pub fn panic_case_associated_bound_item_dropped_as_it_unwinds() {
    through_associated(vec![Noisy(14), Noisy(15)], true);
}

pub fn panic_case_associated_supertrait_item_dropped_as_it_unwinds() {
    through_associated_supertrait(vec![Noisy(18), Noisy(19)], true);
}

pub fn panic_case_standard_projection_dropped_as_it_unwinds() {
    deref_target_while_panicking::<Box<Noisy>>(Noisy(24));
}
