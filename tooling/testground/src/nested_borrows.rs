//! Covers: fixtures::iterators_through_borrows, fixtures::borrowed_callables,
//! fixtures::object_slots, fixtures::borrowed_wrappers.
//! Iterators, closures, references to trait objects and wrappers of a type parameter reached
//! through one `&mut` or more: stepped, called, given another value and lent on; and what a
//! reborrowed box of a trait object is in each place that holds it.

use std::fmt::Debug;
use std::mem::ManuallyDrop;

struct Countdown {
    high: u32,
    low: u32,
}

impl Countdown {
    fn from(high: u32) -> Self {
        Countdown { high, low: 0 }
    }
}

impl Iterator for Countdown {
    type Item = u32;

    fn next(&mut self) -> Option<u32> {
        if self.high == self.low {
            return None;
        }
        self.high -= 1;
        Some(self.high)
    }

    fn nth(&mut self, count: usize) -> Option<u32> {
        println!("nth {count}");
        for _ in 0..count {
            self.next()?;
        }
        self.next()
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        let left = (self.high - self.low) as usize;
        (left, Some(left))
    }
}

impl DoubleEndedIterator for Countdown {
    fn next_back(&mut self) -> Option<u32> {
        if self.high == self.low {
            return None;
        }
        self.low += 1;
        Some(self.low - 1)
    }
}

impl ExactSizeIterator for Countdown {}

impl Drop for Countdown {
    fn drop(&mut self) {
        println!("drop {}..{}", self.low, self.high);
    }
}

fn folded<I: Iterator<Item = u32>>(iterator: I) -> u32 {
    iterator.fold(0, |sum, item| sum * 10 + item)
}

fn stepped<I: Iterator<Item = u32>>(iterator: &mut I) -> (Option<u32>, Option<u32>) {
    (iterator.next(), iterator.nth(1))
}

fn backwards<I>(mut iterator: I) -> (usize, Option<u32>, Vec<u32>)
where
    I: DoubleEndedIterator<Item = u32> + ExactSizeIterator,
{
    (
        iterator.len(),
        iterator.nth_back(1),
        iterator.rev().collect(),
    )
}

fn twice<I: Iterator<Item = u32>>(iterator: &mut I) -> u32 {
    let mut borrowed = iterator;
    println!("{:?}", Iterator::next(&mut &mut borrowed));
    for item in &mut borrowed {
        if item == 3 {
            break;
        }
    }
    folded(&mut borrowed)
}

#[expect(
    clippy::needless_borrows_for_generic_args,
    reason = "a borrow is what the fixture hands over"
)]
fn iterators() {
    let mut source = Countdown::from(6);
    let mut borrowed = &mut source;
    println!("{:?}", stepped(&mut borrowed));
    println!("{:?} {:?}", backwards(&mut borrowed), source.next());
    println!("{}", twice(&mut Countdown::from(6)));
    println!("{}", twice(&mut (1..6)));
    let mut held = Box::new(Countdown::from(7));
    println!("{:?} {:?}", stepped(&mut held), held.size_hint());
    println!("{:?} {}", backwards(&mut &mut held), held.len());
    let mut boxed: Box<dyn Iterator<Item = u32>> = Box::new(Countdown::from(5));
    println!("{:?}", boxed.next());
    println!("{:?}", stepped(&mut boxed));
    let mut borrowed = &mut *boxed;
    println!("{}", folded(&mut borrowed));
    let mut source = Countdown::from(4);
    let mut lent: &mut dyn DoubleEndedIterator<Item = u32> = &mut source;
    println!("{:?}", (&mut lent).rev().take(2).collect::<Vec<_>>());
    println!("{}", folded(&mut lent));
}

fn applied<F: FnMut(u32) -> u32>(mut callable: F) -> u32 {
    callable(4) + callable(5)
}

fn each<I: Iterator<Item = u32>, F: FnMut(u32)>(items: I, mut visitor: F) {
    items.for_each(&mut visitor);
    visitor(9);
}

fn lent<F: FnMut(u32) -> u32>(callable: &mut F) -> u32 {
    let mut again = callable;
    applied(&mut again) + applied(&mut *again)
}

#[expect(
    clippy::needless_borrows_for_generic_args,
    reason = "a borrow is what the fixture hands over"
)]
#[expect(
    clippy::unnecessary_map_on_constructor,
    reason = "the callable is handed to `map`"
)]
fn callables() {
    let mut total = 0;
    let mut adds = |item: u32| {
        total += item;
        total
    };
    println!("{:?}", Some(3).map(&mut adds));
    let mut one = &mut adds;
    let mut two = &mut one;
    println!("{} {}", applied(&mut two), lent(&mut two));
    let sums: Vec<u32> = [1, 2].into_iter().map(&mut two).collect();
    println!("{sums:?}");
    let mut held: &mut dyn FnMut(u32) -> u32 = &mut adds;
    println!("{} {}", applied(&mut held), lent(&mut held));
    println!("{:?} {total}", Some(1).map(held));
    let mut boxed: Box<dyn FnMut(u32) -> u32> = Box::new(|item| item + 1);
    println!(
        "{} {:?}",
        applied(&mut &mut boxed),
        Some(1).map(&mut *boxed)
    );
    let mut pointer: fn(u32) -> u32 = |item| item * 3;
    println!("{} {:?}", applied(&mut pointer), Some(5).map(&mut pointer));
    let mut seen = 0;
    let mut odd = |item: &u32| {
        seen += 1;
        item % 2 == 1
    };
    let mut items = vec![1, 2, 3];
    items.retain(&mut odd);
    println!(
        "{:?} {items:?} {seen}",
        items.iter().copied().find(&mut odd)
    );
    each(1..3, |item| println!("each {item}"));
    let text = String::from("owned");
    let mut named = move |item: u32| format!("{text} {item}");
    println!("{:?} {}", Some(1).map(&mut named), named(2));
}

macro_rules! object {
    ($value:expr) => {
        &$value as &dyn Debug
    };
}

trait Shape {
    fn grow(&mut self) -> u32;

    fn side(&self) -> u32;
}

struct Square(u32);

impl Shape for Square {
    fn grow(&mut self) -> u32 {
        self.0 += 1;
        self.0
    }

    fn side(&self) -> u32 {
        self.0
    }
}

impl Drop for Square {
    fn drop(&mut self) {
        println!("drop {}", self.0);
    }
}

fn pointed<'shape>(slot: &mut &'shape dyn Shape, other: &'shape dyn Shape) {
    *slot = other;
}

fn relent<'shape>(slot: &mut &'shape mut dyn Shape, other: &'shape mut dyn Shape) {
    slot.grow();
    *slot = other;
    slot.grow();
}

fn replaced<T>(slot: &mut T, other: T) -> T {
    std::mem::replace(slot, other)
}

fn same<T>(value: T) -> T {
    value
}

fn slots() {
    let (square, other) = (Square(3), Square(2));
    let mut held: &dyn Shape = &square;
    pointed(&mut held, &other);
    println!("{}", held.side());
    println!("{} {}", replaced(&mut held, &square).side(), held.side());
    let (mut one, mut two) = (Square(10), Square(20));
    let mut held: &mut dyn Shape = &mut one;
    relent(&mut held, &mut two);
    let deeper = &mut &mut held;
    println!("{}", deeper.grow());
    println!("{} {}", one.side(), two.side());
}

#[expect(
    clippy::single_element_loop,
    reason = "an array holds the reborrowed object"
)]
fn reborrowed(which: bool) {
    let mut first: Box<dyn Shape> = Box::new(Square(100));
    let mut second: Box<dyn Shape> = Box::new(Square(200));
    let mut borrowed = &mut *first;
    println!("{}", borrowed.grow());
    borrowed = &mut *second;
    println!("{}", borrowed.grow());
    let shared = &*second;
    let again = &shared;
    println!("{}", again.side());
    let pair = (&mut *first, 1);
    println!("{} {}", pair.0.grow(), pair.1);
    for each in [&mut *first] {
        println!("{}", each.grow());
    }
    let picked = if which { &mut *first } else { &mut *second };
    println!("{}", picked.grow());
    println!("{:?}", Some(&mut *first).map(|shape| shape.grow()));
    println!("{}", same(&mut *first).grow());
    let moved = &mut *first;
    let mut grow = move || moved.grow();
    println!("{}", grow());
}

#[expect(
    clippy::derivable_impls,
    reason = "the value is made by an impl of the program's"
)]
impl Default for Square {
    fn default() -> Self {
        Square(0)
    }
}

fn reset<T: Default>(slot: &mut Box<T>, value: T) -> T {
    let old = std::mem::replace(&mut **slot, value);
    if cfg!(any()) {
        **slot = T::default();
    }
    old
}

#[expect(clippy::replace_box, reason = "a box is given another box whole")]
fn whole<T>(slot: &mut Box<T>, value: T) -> &mut Box<T> {
    *slot = Box::new(value);
    slot
}

fn exchanged<T>(left: &mut Box<T>, right: &mut Box<T>) {
    std::mem::swap(left, right);
    std::mem::swap(&mut **left, &mut **right);
    std::mem::swap(left, right);
}

fn stored<T: Clone>(slot: &mut ManuallyDrop<T>, value: T) -> T {
    let held: &mut T = slot;
    let old = held.clone();
    **slot = value;
    old
}

fn wrappers() {
    let mut held = Box::new(Square(4));
    println!("{}", reset(&mut held, Square(5)).0);
    whole(&mut held, Square(6)).0 += 1;
    let mut other = Box::new(Square(8));
    exchanged(&mut held, &mut other);
    println!("{} {}", held.0, other.0);
    let mut number = Box::new(5_u32);
    println!("{} {number}", reset(&mut number, 6));
    **whole(&mut number, 7) += 1;
    println!("{number}");
    let mut text = ManuallyDrop::new(String::from("one"));
    println!("{} {}", stored(&mut text, String::from("two")), *text);
    let mut count = ManuallyDrop::new(3_u32);
    println!("{} {}", stored(&mut count, 4), *count);
}

/// A macro's own coercion to a standard trait object, held, formatted and kept in a list.
fn expanded() {
    let seven = object!(7);
    println!("{seven:?} {:?}", object!("text"));
    let held = [object!('c'), seven, object!(Some(1.5))];
    println!("{held:?}");
    let (first, second) = (object!(2), 3);
    println!("{first:?} {second}");
}

pub fn main() {
    iterators();
    callables();
    slots();
    reborrowed(true);
    reborrowed(false);
    expanded();
    wrappers();
}
