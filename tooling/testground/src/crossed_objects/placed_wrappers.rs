//! Generic code that takes a closure as a function handed a `&mut` of vectors of lists, heaps,
//! reversed and pinned vectors, `Cow`s and options of the closure, which it changes in place and
//! by putting in elements it then changes: each change is the caller's.

use std::borrow::Cow;
use std::cmp::{Ordering, Reverse};
use std::collections::{BinaryHeap, LinkedList};
use std::pin::Pin;

fn step(by: u8) -> impl Fn(u8) -> u8 + Clone + 'static {
    move |value| value.wrapping_add(by)
}

struct Ranked<F> {
    rank: u8,
    run: F,
}

impl<F> PartialEq for Ranked<F> {
    fn eq(&self, other: &Self) -> bool {
        self.rank == other.rank
    }
}

impl<F> Eq for Ranked<F> {}

impl<F> PartialOrd for Ranked<F> {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl<F> Ord for Ranked<F> {
    fn cmp(&self, other: &Self) -> Ordering {
        self.rank.cmp(&other.rank)
    }
}

fn listed<F: Fn(u8) -> u8>(lists: &mut Vec<LinkedList<F>>, function: F, more: F) {
    if let Some(first) = lists.first_mut() {
        first.push_front(function);
    }
    lists.push(LinkedList::new());
    if let Some(last) = lists.last_mut() {
        last.push_back(more);
    }
}

fn heaped<F: Fn(u8) -> u8>(heaps: &mut Vec<BinaryHeap<Ranked<F>>>, function: F, more: F) {
    if let Some(first) = heaps.first_mut() {
        first.push(Ranked {
            rank: 9,
            run: function,
        });
        first.pop();
    }
    heaps.push(BinaryHeap::new());
    if let Some(last) = heaps.last_mut() {
        last.push(Ranked { rank: 1, run: more });
    }
}

#[expect(
    clippy::type_complexity,
    reason = "the fixture holds a reversed vector beside a pinned box of one"
)]
#[expect(
    clippy::ptr_arg,
    reason = "the fixture hands generic code a `&mut` of the vector itself"
)]
fn wrapped<F: Fn(u8) -> u8 + Unpin>(
    pairs: &mut Vec<(Reverse<Vec<F>>, Pin<Box<Vec<F>>>)>,
    function: F,
    more: F,
) {
    if let Some((reversed, pinned)) = pairs.first_mut() {
        reversed.0.push(function);
        pinned.as_mut().get_mut().push(more);
    }
}

fn owned<F: Fn(u8) -> u8 + Clone>(cows: &mut Vec<Cow<'_, [F]>>, function: F) {
    if let Some(first) = cows.first_mut() {
        first.to_mut().push(function.clone());
    }
    cows.push(Cow::Owned(Vec::new()));
    if let Some(last) = cows.last_mut() {
        last.to_mut().push(function);
    }
}

#[expect(
    clippy::ptr_arg,
    reason = "the fixture hands generic code a `&mut` of the vector itself"
)]
fn optional<F: Fn(u8) -> u8>(options: &mut Vec<Option<Vec<F>>>, function: F) {
    if let Some(Some(first)) = options.first_mut() {
        first.push(function);
    }
}

fn applied<'functions, F: Fn(u8) -> u8 + 'functions>(
    functions: impl Iterator<Item = &'functions F>,
) -> Vec<u8> {
    functions.map(|function| function(1)).collect()
}

pub(super) fn placed_wrappers() {
    let mut lists = vec![LinkedList::from([step(1)])];
    listed(&mut lists, step(2), step(3));
    let lists: Vec<Vec<u8>> = lists.iter().map(|list| applied(list.iter())).collect();
    println!("{lists:?}");

    let mut heaps = vec![BinaryHeap::from([Ranked {
        rank: 5,
        run: step(10),
    }])];
    heaped(&mut heaps, step(11), step(12));
    let heaps: Vec<Vec<(u8, u8)>> = heaps
        .iter()
        .map(|heap| {
            heap.iter()
                .map(|ranked| (ranked.rank, (ranked.run)(1)))
                .collect()
        })
        .collect();
    println!("{heaps:?}");

    let mut pairs = vec![(Reverse(vec![step(20)]), Box::pin(vec![step(21)]))];
    wrapped(&mut pairs, step(22), step(23));
    let pairs: Vec<(Vec<u8>, Vec<u8>)> = pairs
        .iter()
        .map(|(reversed, pinned)| (applied(reversed.0.iter()), applied(pinned.iter())))
        .collect();
    println!("{pairs:?}");

    let first = [step(30)];
    let mut cows = vec![Cow::Borrowed(&first[..])];
    owned(&mut cows, step(31));
    let cows: Vec<Vec<u8>> = cows.iter().map(|cow| applied(cow.iter())).collect();
    println!("{cows:?}");

    let mut options = vec![Some(vec![step(40)]), None];
    optional(&mut options, step(41));
    let options: Vec<Option<Vec<u8>>> = options
        .iter()
        .map(|option| option.as_ref().map(|functions| applied(functions.iter())))
        .collect();
    println!("{options:?}");
}
