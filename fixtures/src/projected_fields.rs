//! Types whose fields name projections of their parameters: one holding fused iterators of
//! parameters it does not bound, as itertools' `Interleave` does, cloned through a derived
//! `Clone`; one holding the last item its iterator gave, with a derived `Debug` and methods of its
//! own; an enum of an item; and a list of items that holds itself. Each is made at concrete types
//! and in generic code.

use std::fmt::Debug;
use std::iter::Fuse;

/// Takes from two iterators in turn, the rest of the longer once the shorter ends.
#[derive(Clone)]
struct Interleave<I, J> {
    left: Fuse<I>,
    right: Fuse<J>,
    left_next: bool,
}

fn interleave<I: IntoIterator, J: IntoIterator<Item = I::Item>>(
    left: I,
    right: J,
) -> Interleave<I::IntoIter, J::IntoIter> {
    Interleave {
        left: left.into_iter().fuse(),
        right: right.into_iter().fuse(),
        left_next: false,
    }
}

impl<I: Iterator, J: Iterator<Item = I::Item>> Iterator for Interleave<I, J> {
    type Item = I::Item;

    fn next(&mut self) -> Option<I::Item> {
        self.left_next = !self.left_next;
        if self.left_next {
            match self.left.next() {
                None => self.right.next(),
                item => item,
            }
        } else {
            match self.right.next() {
                None => self.left.next(),
                item => item,
            }
        }
    }
}

/// Remembers the last item its iterator gave.
#[derive(Debug)]
struct Remembering<I: Iterator> {
    inner: I,
    last: Option<I::Item>,
    taken: usize,
}

impl<I: Iterator> Remembering<I>
where
    I::Item: Clone,
{
    fn new(inner: I) -> Self {
        Remembering {
            inner,
            last: None,
            taken: 0,
        }
    }

    fn last_given(&self) -> Option<&I::Item> {
        self.last.as_ref()
    }
}

impl<I: Iterator> Iterator for Remembering<I>
where
    I::Item: Clone,
{
    type Item = I::Item;

    fn next(&mut self) -> Option<I::Item> {
        let item = self.inner.next()?;
        self.last = Some(item.clone());
        self.taken += 1;
        Some(item)
    }
}

/// Counts down to one.
#[derive(Debug)]
struct Countdown(u8);

impl Iterator for Countdown {
    type Item = u8;

    fn next(&mut self) -> Option<u8> {
        let current = self.0;
        self.0 = current.checked_sub(1)?;
        (current > 0).then_some(current)
    }
}

/// An item, or none yet.
#[derive(Debug)]
enum Slot<I: Iterator> {
    Empty,
    Held(I::Item),
}

fn first_slot<I: Iterator>(mut items: I) -> Slot<I> {
    match items.next() {
        Some(item) => Slot::Held(item),
        None => Slot::Empty,
    }
}

/// The items of an iterator, each holding the rest.
struct Chain<I: Iterator> {
    item: I::Item,
    rest: Option<Box<Chain<I>>>,
}

fn chained<I: Iterator>(mut items: I) -> Option<Chain<I>> {
    let item = items.next()?;
    Some(Chain {
        item,
        rest: chained(items).map(Box::new),
    })
}

fn chain_items<I: Iterator>(chain: &Chain<I>) -> Vec<&I::Item> {
    let mut items = vec![&chain.item];
    let mut rest = &chain.rest;
    while let Some(next) = rest {
        items.push(&next.item);
        rest = &next.rest;
    }
    items
}

/// The first two of `words`, the last a `Remembering` made in generic code kept, and how many
/// it took.
fn remembered<I: Iterator<Item = T>, T: Clone + Debug>(words: I) -> (Vec<T>, Option<T>, usize) {
    let mut remembering = Remembering::new(words);
    let taken: Vec<T> = remembering.by_ref().take(2).collect();
    let last = remembering.last_given().cloned();
    (taken, last, remembering.taken)
}

pub fn main() {
    let woven = interleave(vec![1, 3, 5, 7], vec![2, 4]);
    let copy = woven.clone();
    println!("{:?}", woven.collect::<Vec<i32>>());
    println!("{:?}", copy.skip(1).collect::<Vec<i32>>());
    let words = interleave(["a", "c"], vec!["b", "d", "e"]);
    println!("{:?}", words.collect::<Vec<&str>>());

    let mut remembering =
        Remembering::new(vec![String::from("one"), String::from("two")].into_iter());
    println!("{:?}", remembering.next());
    println!("{:?}", remembering.last_given());
    let mut counting = Remembering::new(Countdown(3));
    counting.next();
    counting.next();
    println!("{counting:?}");
    println!("{:?}", remembered([3u8, 1, 4, 1].into_iter()));
    println!("{:?}", remembered(interleave(vec!['x'], vec!['y', 'z'])));

    println!("{:?}", first_slot(Countdown(2)));
    println!("{:?}", first_slot(Countdown(0)));

    if let Some(chain) = chained("abc".chars()) {
        println!("{:?}", chain_items(&chain));
    }
}
