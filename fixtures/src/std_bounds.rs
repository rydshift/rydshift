//! Bounds by the standard library's traits.

use std::borrow::{Borrow, BorrowMut};
use std::fmt::Display;
use std::future::Future;
use std::pin::Pin;
use std::rc::Rc;
use std::task::{Context, Poll, Waker};

/// Bounded by traits that only mark what a type may do.
fn shared<T: Send + Sync + Display>(value: T) -> String {
    format!("shared {value}")
}

fn named<T: std::any::Any + Display>(value: T) -> String {
    format!("named {value}")
}

fn pinned<F: Future<Output = i32> + Unpin>(mut future: F) -> Option<i32> {
    let mut context = Context::from_waker(Waker::noop());
    match Pin::new(&mut future).poll(&mut context) {
        Poll::Ready(value) => Some(value),
        Poll::Pending => None,
    }
}

/// Bounded by traits that borrow a value as another type.
fn length<T: AsRef<str>>(value: T) -> usize {
    value.as_ref().len()
}

fn first_byte<T: AsRef<[u8]>>(value: T) -> Option<u8> {
    value.as_ref().first().copied()
}

fn total<T: Borrow<[i32]>>(values: T) -> i32 {
    values.borrow().iter().sum()
}

fn is_key<K: Borrow<str>>(key: K) -> bool {
    key.borrow() == "key"
}

fn shown<T: Borrow<String>>(value: T) -> String {
    format!("<{}>", value.borrow())
}

fn bump<T: AsMut<[i32]>>(mut values: T) -> T {
    if let Some(first) = values.as_mut().first_mut() {
        *first += 1;
    }
    values
}

fn measured<T: AsMut<str>>(mut text: T) -> usize {
    text.as_mut().len()
}

fn grow<T: BorrowMut<Vec<i32>>>(mut values: T) -> usize {
    values.borrow_mut().push(4);
    values.borrow_mut().len()
}

fn doubled<T: BorrowMut<i32>>(mut value: T) -> i32 {
    *value.borrow_mut() *= 2;
    *value.borrow()
}

/// Bounded by traits that make an owned value.
fn text<T: ToString>(value: T) -> String {
    value.to_string()
}

fn owned<T: ToOwned + ?Sized>(value: &T) -> T::Owned {
    value.to_owned()
}

#[derive(Clone, Debug)]
struct Tally {
    count: i32,
}

/// Bounded by what an iterator does beside stepping forward.
fn ends<I: DoubleEndedIterator<Item = i32>>(mut values: I) -> (Option<i32>, Option<i32>) {
    let back = values.next_back();
    (values.next(), back)
}

fn backwards<I: DoubleEndedIterator<Item = i32>>(values: I) -> Vec<i32> {
    values.map(|value| value * 10).rev().collect()
}

fn counted<I: ExactSizeIterator<Item = i32>>(values: I) -> usize {
    values.len()
}

/// The numbers from `low` up to `high`, from either end, and as many as are left.
struct Span {
    low: i32,
    high: i32,
}

impl Iterator for Span {
    type Item = i32;

    fn next(&mut self) -> Option<i32> {
        (self.low < self.high).then(|| {
            self.low += 1;
            self.low - 1
        })
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        let left = usize::try_from(self.high - self.low).unwrap_or(0);
        (left, Some(left))
    }
}

impl DoubleEndedIterator for Span {
    fn next_back(&mut self) -> Option<i32> {
        (self.low < self.high).then(|| {
            self.high -= 1;
            self.high
        })
    }
}

impl ExactSizeIterator for Span {}

/// Bounded by traits that make a value of many, or take many in.
fn summed_into<S: std::iter::Sum<i32>>(values: &[i32]) -> S {
    values.iter().copied().sum()
}

fn multiplied<S: std::iter::Product<i32>>(values: Vec<i32>) -> S {
    values.into_iter().product()
}

fn filled<T: Extend<i32>>(mut target: T) -> T {
    target.extend([1, 2]);
    target.extend(vec![3]);
    target
}

/// How many numbers it was made of or took in, and their total.
#[derive(Debug, Default)]
struct Ledger {
    count: i32,
    total: i32,
}

impl std::iter::Sum<i32> for Ledger {
    fn sum<I: Iterator<Item = i32>>(values: I) -> Self {
        values.fold(Ledger::default(), |ledger, value| Ledger {
            count: ledger.count + 1,
            total: ledger.total + value,
        })
    }
}

impl Extend<i32> for Ledger {
    fn extend<T: IntoIterator<Item = i32>>(&mut self, values: T) {
        for value in values {
            self.count += 1;
            self.total += value;
        }
    }
}

struct Name(String);

impl AsRef<str> for Name {
    fn as_ref(&self) -> &str {
        &self.0
    }
}

pub fn main() {
    println!("{}", shared(7));
    println!("{}", shared("text"));
    println!("{}", named(2.5));
    println!("{:?}", pinned(std::future::ready(3)));

    let held = String::from("de");
    println!(
        "{}",
        length("abc") + length(String::from("de")) + length(&held)
    );
    println!("{}", length(Name(String::from("name"))));
    println!(
        "{:?} {:?} {:?}",
        first_byte("xyz"),
        first_byte(vec![9u8]),
        first_byte("")
    );
    let boxed: Box<[i32]> = Box::new([10, 20]);
    println!("{}", total(vec![1, 2, 3]) + total([4, 5]) + total(boxed));
    println!("{} {}", is_key("key"), is_key(String::from("other")));
    println!(
        "{} {}",
        shown(String::from("plain")),
        shown(Rc::new(String::from("shared")))
    );
    println!("{:?} {:?}", bump(vec![1, 2]), bump([7, 8]));
    println!("{}", grow(vec![1]));
    println!("{}", measured(String::from("four")));
    let mut kept = vec![0];
    println!("{} {kept:?}", grow(&mut kept));
    let mut number = 5;
    println!("{} {}", doubled(3), doubled(&mut number));
    println!("{number}");
    let phrase = String::from("viewed");
    let viewed: &str = phrase.as_ref();
    let bytes: &[u8] = phrase.as_ref();
    println!("{viewed} {}", bytes.len());

    println!("{} {} {}", text(5), text('c'), text("str"));
    println!("{} {:?}", owned("text"), owned(&[1, 2][..]));
    // An owned value is a clone, which changes apart from what it was made from.
    let original = Tally { count: 1 };
    let mut made = owned(&original);
    made.count += 1;
    let mut cloned = original.to_owned();
    cloned.count = 10;
    println!("{original:?} {made:?} {cloned:?}");
    let tallies = [Tally { count: 3 }];
    let mut gathered = tallies.to_owned();
    gathered[0].count = 4;
    println!("{tallies:?} {gathered:?}");
    let names: Vec<String> = ["a", "b"].iter().map(ToString::to_string).collect();
    println!("{names:?}");

    println!(
        "{:?} {:?}",
        ends(vec![1, 2, 3].into_iter()),
        ends(Span { low: 0, high: 3 })
    );
    println!(
        "{:?} {:?}",
        backwards([1, 2].into_iter()),
        backwards(Span { low: 5, high: 8 })
    );
    println!(
        "{} {}",
        counted(vec![1, 2, 3].into_iter()),
        counted(Span { low: 2, high: 9 })
    );

    println!(
        "{} {:?}",
        summed_into::<i32>(&[1, 2, 3]),
        summed_into::<Ledger>(&[4, 5])
    );
    println!("{}", multiplied::<i32>(vec![2, 3, 4]));
    let summed: Ledger = vec![7, 8].into_iter().sum();
    println!("{summed:?}");
    println!("{:?} {:?}", filled(vec![0]), filled(Ledger::default()));
    let mut taken = Ledger::default();
    taken.extend([10, 20]);
    println!("{taken:?}");
}
