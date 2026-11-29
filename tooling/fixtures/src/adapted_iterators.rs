//! Iterators of the crate's wrapped by the standard library's adapters beside its receiver, as
//! `zip` and `chain` take one, then stepped from the back; a `dyn Future` polled through generic
//! code; one-ended ranges asked what they contain; a tree's range of a pair of bounds; slices and
//! text indexed by a pair of bounds held as a value; `()` extended; and a `dyn fmt::Write`.

use std::collections::BTreeMap;
use std::fmt::Write;
use std::future::Future;
use std::ops::Bound;
use std::pin::Pin;
use std::task::{Context, Poll, Waker};

struct Countdown(u8);

impl Iterator for Countdown {
    type Item = u8;

    fn next(&mut self) -> Option<u8> {
        if self.0 == 0 {
            None
        } else {
            self.0 -= 1;
            Some(self.0)
        }
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        (usize::from(self.0), Some(usize::from(self.0)))
    }
}

impl DoubleEndedIterator for Countdown {
    fn next_back(&mut self) -> Option<u8> {
        self.next().map(|value| value + 100)
    }
}

impl ExactSizeIterator for Countdown {}

fn back<I: DoubleEndedIterator>(mut iterator: I) -> Option<I::Item> {
    iterator.next_back()
}

fn length<I: ExactSizeIterator>(iterator: I) -> usize {
    iterator.len()
}

fn polled<F: Future + ?Sized>(future: Pin<&mut F>) -> Poll<F::Output> {
    future.poll(&mut Context::from_waker(Waker::noop()))
}

fn boxed(value: u8) -> Pin<Box<dyn Future<Output = u8>>> {
    Box::pin(async move { value + 1 })
}

/// A struct holding an adapter at a type parameter it does not bound: a value of it is made
/// only of a function the adapter's impl of `Iterator` takes.
struct Held<F> {
    filtered: std::iter::Filter<std::vec::IntoIter<u32>, F>,
}

fn held(threshold: u32) -> Held<impl FnMut(&u32) -> bool> {
    Held {
        filtered: vec![5_u32, 10, 15, 20]
            .into_iter()
            .filter(move |value| *value > threshold),
    }
}

fn held_adapters() {
    let mut held = held(9);
    let _ = held.filtered.next();
    println!("held {:?}", held.filtered.collect::<Vec<_>>());
}

#[expect(
    clippy::useless_vec,
    reason = "the fixture holds iterators and bounds over a vector"
)]
#[expect(
    clippy::needless_borrows_for_generic_args,
    reason = "the fixture holds an iterator of the crate's handed on through `&mut`"
)]
pub fn main() {
    held_adapters();
    let zipped: Vec<(u8, u8)> = Countdown(2).zip(Countdown(2)).rev().collect();
    let chained: Vec<u8> = Countdown(1).chain(Countdown(2)).rev().collect();
    println!("{zipped:?} {chained:?}");
    let values = vec![1u8, 2, 3];
    let mut countdown = Countdown(3);
    println!(
        "{:?} {:?} {:?} {} {} {}",
        back(&mut values.iter()),
        back(Box::new(Countdown(2))),
        back(&mut countdown),
        length(Box::new(values.iter())),
        length(&mut Countdown(4)),
        countdown.len()
    );

    let mut first = boxed(1);
    let mut list: Vec<Pin<Box<dyn Future<Output = u8>>>> = vec![boxed(2), Box::pin(async { 9 })];
    let polls: Vec<Poll<u8>> = list
        .iter_mut()
        .map(|future| polled(future.as_mut()))
        .collect();
    println!("{:?} {polls:?}", polled(first.as_mut()));

    println!(
        "{} {} {} {} {}",
        (2..).contains(&1),
        (..3).contains(&2),
        (..=3u8).contains(&3),
        (1.5f64..).contains(&f64::NAN),
        ("b"..).contains(&"c")
    );

    let tree = BTreeMap::from([(1u8, 'a'), (2, 'b'), (3, 'c')]);
    let after: Vec<_> = tree
        .range((Bound::Excluded(1u8), Bound::Unbounded))
        .collect();
    let between: Vec<_> = tree
        .range((Bound::Included(&2u8), Bound::Included(&3u8)))
        .collect();
    println!("{after:?} {between:?}");

    let values = vec![1u8, 2, 3, 4];
    let bounds = (Bound::Included(1usize), Bound::Excluded(3));
    let text_bounds = (Bound::Excluded(0usize), Bound::Included(2));
    println!(
        "{:?} {} {:?}",
        &values[bounds],
        &"hello"[text_bounds],
        values.get(bounds)
    );

    let mut unit = ();
    unit.extend([(), ()]);
    let mut written: Box<dyn Write> = Box::new(String::new());
    let outcome = write!(written, "{unit:?}-{}", 7);
    println!("{outcome:?}");
}
