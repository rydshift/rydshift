//! Standard iterable traits selected through generic bounds.

use std::collections::{BTreeMap, BTreeSet, BinaryHeap, HashMap, HashSet, VecDeque};
use std::iter::{FromIterator, Product, Sum};
use std::num::{Saturating, Wrapping};
use std::time::Duration;

#[derive(Debug)]
struct Loud(&'static str);

impl Drop for Loud {
    fn drop(&mut self) {
        println!("drop {}", self.0);
    }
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

pub fn main() {
    println!(
        "first {:?}",
        first(Some(Loud("option"))).map(|value| value.0)
    );
    let deque = VecDeque::from([Loud("front"), Loud("back")]);
    println!("deque {:?}", first(deque).map(|value| value.0));
    println!("btree map {}", count(BTreeMap::from([(1, 2)])));
    println!("btree set {}", count(BTreeSet::from([1])));
    println!("heap {}", count(BinaryHeap::from([1])));
    println!("hash map {}", count(HashMap::from([(1, 2)])));
    println!("hash set {}", count(HashSet::from([1])));

    let gathered: Vec<Loud> = gathered(vec![Loud("gathered")]);
    println!("gathered {}", gathered.len());
    let extended: Vec<Loud> = extended(Vec::new(), vec![Loud("extended")]);
    println!("extended {}", extended.len());

    println!("reversed {:?}", reversed(vec![1, 2, 3].into_iter()));
    println!("length {}", length(vec![1, 2, 3].into_iter()));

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

pub fn panic_case_duration_sum_overflow() {
    let _: Duration = summed(vec![Duration::MAX, Duration::from_nanos(1)]);
}
