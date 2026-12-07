//! Covers: fixtures::forwarded_iterator_witnesses, fixtures::std_iterable_witnesses,
//! fixtures::boxed_iterators, fixtures::loop_sources.
//! An iterator reached through what holds it: a box forwards `next`, `size_hint`, `nth`,
//! `next_back` and `len` and takes Rust's defaults for the rest (an override of `fold` it holds
//! is not called, and generic code folding the iterator itself calls it); a `&mut`, a
//! `Box<dyn Iterator>` and a box of a box handed to generic code; the standard iterable traits
//! through bounds; `for` loops over lent, boxed and borrowed sources.

use std::collections::{BTreeMap, BTreeSet, BinaryHeap, HashMap, HashSet, VecDeque};
use std::iter::{Product, Sum};
use std::num::{Saturating, Wrapping};
use std::time::Duration;

use crate::kit::Loud;

/// Counts down, saying which of its methods is called; its own `nth` and `fold` replace the
/// defaults.
struct Countdown(u32);

impl Iterator for Countdown {
    type Item = u32;

    fn next(&mut self) -> Option<u32> {
        println!("next {}", self.0);
        self.0 = self.0.checked_sub(1)?;
        Some(self.0)
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        let left = usize::try_from(self.0).unwrap_or(usize::MAX);
        (left, Some(left))
    }

    fn nth(&mut self, n: usize) -> Option<u32> {
        println!("nth {n}");
        for _ in 0..n {
            self.next()?;
        }
        self.next()
    }

    fn fold<B, F: FnMut(B, u32) -> B>(self, init: B, mut f: F) -> B {
        println!("own fold");
        let mut accumulated = init;
        for value in (0..self.0).rev() {
            accumulated = f(accumulated, value);
        }
        accumulated
    }
}

impl DoubleEndedIterator for Countdown {
    fn next_back(&mut self) -> Option<u32> {
        println!("next_back {}", self.0);
        self.0 = self.0.checked_sub(1)?;
        Some(0)
    }
}

fn total<I: Iterator<Item = u32>>(iterator: I) -> u32 {
    let mut sum = 0;
    for item in iterator {
        sum += item;
    }
    sum
}

fn folded<I: Iterator<Item = u32>>(iterator: I) -> u32 {
    iterator.fold(0, |sum, item| sum * 10 + item)
}

fn saturated<I: Iterator<Item = u32>>(items: I) -> u32 {
    items.fold(0, |sum, value| {
        sum.saturating_mul(1000).saturating_add(value)
    })
}

fn back<I: DoubleEndedIterator<Item = u32> + ?Sized>(iterator: &mut I) -> Option<u32> {
    iterator.next_back()
}

fn firsts<I: Iterator<Item = u32>>(mut iterator: I) -> Option<u32> {
    iterator.next()
}

fn bounded<I: Iterator<Item = u32>>(mut iterator: I) -> Option<u32> {
    for item in &mut iterator {
        if item == 2 {
            break;
        }
    }
    iterator.next()
}

fn twice_borrowed<I: Iterator<Item = u32>>(iterator: &mut I) {
    let mut borrowed = iterator;
    for item in &mut borrowed {
        println!("twice borrowed {item}");
    }
}

#[expect(
    clippy::while_let_on_iterator,
    reason = "`next` of a box of an iterator"
)]
#[expect(
    clippy::unnecessary_fold,
    reason = "the default `fold` a box takes over its own `next`"
)]
#[expect(
    clippy::double_ended_iterator_last,
    reason = "`last` dispatching through the iterator's `fold` override"
)]
fn boxes() {
    let mut boxed = Box::new(Countdown(5));
    println!(
        "{:?} {:?} {:?}",
        boxed.next(),
        boxed.nth(1),
        boxed.size_hint()
    );
    println!("{:?}", boxed.next_back());
    println!("{}", boxed.fold(0, |sum, value| sum + value));
    let mut held = Box::new(Countdown(3));
    while let Some(value) = held.next() {
        println!("got {value}");
    }
    println!(
        "{} last {:?}",
        Box::new(Countdown(3)).sum::<u32>(),
        Countdown(3).last()
    );
    println!(
        "{} {}",
        total(Box::new(Countdown(4))),
        total(Box::new(vec![1_u32, 2, 3].into_iter()))
    );
    let object: Box<dyn Iterator<Item = u32>> = Box::new(Countdown(5));
    let mapped: Box<dyn Iterator<Item = u32>> = Box::new((1_u32..4).map(|value| value * 10));
    println!("{} {:?}", total(object), firsts(mapped));
    let mut countdown = Countdown(3);
    println!(
        "{} {:?}",
        total(&mut countdown),
        firsts(Box::new(Box::new(Countdown(2))))
    );
    let mut source = Countdown(5);
    let mut borrowed = &mut source;
    println!("{:?} {}", borrowed.next(), folded(&mut borrowed));
    println!("{:?} {}", source.next(), Box::new(Countdown(6)).count());
    println!("{}", saturated(Countdown(5)));
    let mut concrete = vec![1_u32, 2, 3].into_iter();
    let ends: &mut dyn DoubleEndedIterator<Item = u32> = &mut concrete;
    println!("{:?} {:?}", back(ends), ends.next());
}

fn loops() {
    let mut values = [1, 2, 3];
    let window: &mut [i32] = &mut values[1..];
    for value in window {
        *value *= 10;
    }
    let boxed_slice: Box<[i32]> = vec![4, 5].into_boxed_slice();
    for value in &boxed_slice {
        println!("borrowed boxed {value}");
    }
    let mut boxed_slice = boxed_slice;
    let viewed: &mut [i32] = boxed_slice.as_mut();
    viewed[0] = 40;
    for value in boxed_slice {
        println!("boxed {value}");
    }
    let boxed: Box<dyn Iterator<Item = i32>> = Box::new([6, 7].into_iter().map(|value| value + 1));
    for value in boxed {
        println!("boxed iterator {value}");
    }
    println!("{values:?} {:?}", bounded(Countdown(4)));
    twice_borrowed(&mut Countdown(3));
    for item in Box::new(Countdown(2)) {
        println!("boxed countdown {item}");
    }
    let mut held = Box::new(Countdown(3));
    for item in &mut held {
        if item == 1 {
            break;
        }
    }
    println!("left {:?}", held.next());
}

fn first<I: IntoIterator>(values: I) -> Option<I::Item> {
    values.into_iter().next()
}

fn count<I: IntoIterator>(values: I) -> usize {
    values.into_iter().count()
}

fn gathered<T, C: FromIterator<T>>(values: Vec<T>) -> C {
    values.into_iter().collect()
}

fn extended<T, C: Extend<T>>(mut collection: C, values: Vec<T>) -> C {
    collection.extend(values);
    collection
}

fn reversed<I: DoubleEndedIterator>(values: I) -> Vec<I::Item> {
    values.rev().collect()
}

fn length<I: ExactSizeIterator>(values: I) -> usize {
    values.len()
}

fn summed<T, S: Sum<T>>(values: Vec<T>) -> S {
    values.into_iter().sum()
}

fn multiplied<T, P: Product<T>>(values: Vec<T>) -> P {
    values.into_iter().product()
}

fn witnesses() {
    println!(
        "first {:?} {:?}",
        first(Some(Loud("option"))).map(|value| value.0),
        first(VecDeque::from([Loud("front"), Loud("back")])).map(|value| value.0)
    );
    println!(
        "counts {} {} {} {} {}",
        count(BTreeMap::from([(1, 2)])),
        count(BTreeSet::from([1])),
        count(BinaryHeap::from([1])),
        count(HashMap::from([(1, 2)])),
        count(HashSet::from([1]))
    );
    let gathered: Vec<Loud> = gathered(vec![Loud("gathered")]);
    let extended: Vec<Loud> = extended(Vec::new(), vec![Loud("extended")]);
    println!(
        "{} {} {:?} {}",
        gathered.len(),
        extended.len(),
        reversed(vec![1, 2, 3].into_iter()),
        length(vec![1, 2, 3].into_iter())
    );
    let option: Option<i32> = summed(vec![Some(1), Some(2)]);
    let result: Result<i32, &str> = multiplied(vec![Ok(2), Ok(3)]);
    let wrapped: Wrapping<i32> = summed(vec![Wrapping(1), Wrapping(2)]);
    let saturated: Saturating<u8> = summed(vec![Saturating(250), Saturating(20)]);
    let duration: Duration = summed(vec![Duration::from_secs(1), Duration::from_secs(2)]);
    println!(
        "accumulated {option:?} {result:?} {} {} {}",
        wrapped.0,
        saturated.0,
        duration.as_secs()
    );
}

pub fn main() {
    boxes();
    loops();
    witnesses();
}

pub fn panic_case_duration_sum_overflow() {
    let _: Duration = summed(vec![Duration::MAX, Duration::from_nanos(1)]);
}
