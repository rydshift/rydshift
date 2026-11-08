//! Covers: fixtures::std_bounds.
//! Bounds by the standard library's traits, each handed the witness of the type the caller
//! chose: markers (`Send + Sync`, `Any`, `Future + Unpin`); `AsRef`, `AsMut`, `Borrow` and
//! `BorrowMut` at text, slices, boxes, `Rc` and `&mut`; `ToString`, `ToOwned`, `Clone`, `Copy`
//! and `Default` at standard types; formatting through `&mut`; `Ord` and `Hash` through
//! `ManuallyDrop` and `Pin`; ranges of the crate's handed to `drain`, `splice` and B-tree
//! `range`, a range of one type containing items of another; `DoubleEndedIterator` and
//! `ExactSizeIterator`; `Sum`, `Product` and `Extend` into numbers and a type of the crate's.

mod iterators;

use std::borrow::{Borrow, BorrowMut};
use std::cmp::Ordering;
use std::collections::{BTreeMap, BinaryHeap, VecDeque};
use std::fmt::{Debug, Display};
use std::future::Future;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::mem::ManuallyDrop;
use std::ops::{Bound, RangeBounds};
use std::pin::Pin;
use std::process::ExitCode;
use std::rc::{Rc, Weak};
use std::sync::atomic::{AtomicI32, AtomicUsize, Ordering as AtomicOrdering};
use std::task::{Context, Poll, Waker};

fn shared<T: Send + Sync + Display>(value: T) -> String {
    format!("shared {value}")
}

fn named<T: std::any::Any + Display>(value: T) -> String {
    format!("named {value}")
}

fn pinned<F: Future<Output = i32> + Unpin>(mut future: F) -> Option<i32> {
    match Pin::new(&mut future).poll(&mut Context::from_waker(Waker::noop())) {
        Poll::Ready(value) => Some(value),
        Poll::Pending => None,
    }
}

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

fn incremented<T: AsMut<i32>>(mut value: T) -> i32 {
    *value.as_mut() += 1;
    *value.as_mut()
}

fn grow<T: BorrowMut<Vec<i32>>>(mut values: T) -> usize {
    values.borrow_mut().push(4);
    values.borrow_mut().len()
}

fn doubled<T: BorrowMut<i32>>(mut value: T) -> i32 {
    *value.borrow_mut() *= 2;
    *value.borrow()
}

fn text<T: ToString>(value: T) -> String {
    value.to_string()
}

fn owned<T: ToOwned + ?Sized>(value: &T) -> T::Owned {
    value.to_owned()
}

fn copied<T: Copy>(value: &T) -> T {
    *value
}

fn made<T: Default>() -> T {
    T::default()
}

fn traits<T: Clone + Debug + Ord + Hash>(left: &T, right: &T) {
    let copy = left.clone();
    let mut hasher = DefaultHasher::new();
    copy.hash(&mut hasher);
    println!("{copy:?} {:?} {}", left.cmp(right), hasher.finish());
}

#[derive(Clone, Debug)]
struct Tally {
    count: i32,
}

static DEFAULT_CALLS: AtomicUsize = AtomicUsize::new(0);

struct DefaultBomb(usize);

impl Default for DefaultBomb {
    fn default() -> Self {
        let index = DEFAULT_CALLS.fetch_add(1, AtomicOrdering::Relaxed);
        println!("default {index}");
        if index == 2 {
            std::panic::panic_any("default failed");
        }
        Self(index)
    }
}

impl Drop for DefaultBomb {
    fn drop(&mut self) {
        println!("drop {}", self.0);
    }
}

#[derive(Clone, Copy, Debug, PartialEq, PartialOrd)]
struct RangeEnd(i32);

#[derive(Clone, Copy, Debug, PartialEq)]
struct RangeItem(i16);

impl PartialEq<RangeItem> for RangeEnd {
    fn eq(&self, other: &RangeItem) -> bool {
        self.0 == i32::from(other.0)
    }
}

impl PartialOrd<RangeItem> for RangeEnd {
    fn partial_cmp(&self, other: &RangeItem) -> Option<Ordering> {
        self.0.partial_cmp(&i32::from(other.0))
    }
}

impl PartialEq<RangeEnd> for RangeItem {
    fn eq(&self, other: &RangeEnd) -> bool {
        i32::from(self.0) == other.0
    }
}

impl PartialOrd<RangeEnd> for RangeItem {
    fn partial_cmp(&self, other: &RangeEnd) -> Option<Ordering> {
        i32::from(self.0).partial_cmp(&other.0)
    }
}

/// A range of the crate's whose consumers ask its witness for both ends.
struct Window {
    start: usize,
    end: usize,
}

impl RangeBounds<usize> for Window {
    fn start_bound(&self) -> Bound<&usize> {
        println!("window start {}", self.start);
        Bound::Included(&self.start)
    }

    fn end_bound(&self) -> Bound<&usize> {
        println!("window end {}", self.end);
        Bound::Excluded(&self.end)
    }
}

struct TreeWindow {
    start: u8,
    end: u8,
}

impl Drop for TreeWindow {
    fn drop(&mut self) {
        println!("tree window dropped");
    }
}

impl RangeBounds<u8> for TreeWindow {
    fn start_bound(&self) -> Bound<&u8> {
        println!("tree window start {}", self.start);
        Bound::Included(&self.start)
    }

    fn end_bound(&self) -> Bound<&u8> {
        println!("tree window end {}", self.end);
        Bound::Excluded(&self.end)
    }
}

struct TextWindow;

impl RangeBounds<str> for TextWindow {
    fn start_bound(&self) -> Bound<&str> {
        Bound::Included("ant")
    }

    fn end_bound(&self) -> Bound<&str> {
        Bound::Excluded("cat")
    }
}

struct Name(String);

impl AsRef<str> for Name {
    fn as_ref(&self) -> &str {
        &self.0
    }
}

fn markers_and_defaults() {
    let mut formatted = 255_i32;
    println!("{:o}", &mut formatted);
    println!("{:x}", &mut formatted);
    println!("{:X}", &mut formatted);
    println!("{:b}", &mut formatted);
    let mut exponent = 12.5_f64;
    println!("{:e}", &mut exponent);
    println!("{:E}", &mut exponent);
    let one: (String,) = Default::default();
    let array: [u8; 3] = made();
    let weak: Weak<u8> = made();
    let mut heap: BinaryHeap<String> = made();
    heap.push(String::from("heap"));
    let atomic: AtomicI32 = made();
    let pin: Pin<Box<i32>> = made();
    let manual: ManuallyDrop<String> = made();
    let exit: ExitCode = made();
    println!(
        "defaults {one:?} {array:?} {} {:?} {atomic:?} {pin} {manual:?} {exit:?}",
        weak.strong_count(),
        heap.peek()
    );
    println!(
        "{} {} {} {:?}",
        shared(7),
        shared("text"),
        named(2.5),
        pinned(std::future::ready(3))
    );
}

fn borrows() {
    let held = String::from("de");
    println!(
        "{} {}",
        length("abc") + length(String::from("de")) + length(&held),
        length(Name(String::from("name")))
    );
    println!(
        "{:?} {:?} {:?}",
        first_byte("xyz"),
        first_byte(vec![9u8]),
        first_byte("")
    );
    let boxed: Box<[i32]> = Box::new([10, 20]);
    println!(
        "{} {} {}",
        total(vec![1, 2, 3]) + total([4, 5]) + total(boxed),
        is_key("key"),
        is_key(String::from("other"))
    );
    println!(
        "{} {}",
        shown(String::from("plain")),
        shown(Rc::new(String::from("shared")))
    );
    println!(
        "{:?} {:?} {} {} {}",
        bump(vec![1, 2]),
        bump([7, 8]),
        grow(vec![1]),
        measured(String::from("four")),
        incremented(Box::new(4))
    );
    let mut kept = vec![0];
    let mut number = 5;
    println!(
        "{} {kept:?} {} {}",
        grow(&mut kept),
        doubled(3),
        doubled(&mut number)
    );
    let range = RangeEnd(2)..RangeEnd(7);
    println!(
        "{number} {} {}",
        range.contains(&RangeItem(4)),
        range.contains(&RangeItem(9))
    );
    let phrase = String::from("viewed");
    let viewed: &str = phrase.as_ref();
    let bytes: &[u8] = phrase.as_ref();
    println!("{viewed} {}", bytes.len());
}

fn windows() {
    let mut values = vec![0, 1, 2, 3, 4];
    let removed: Vec<_> = values.drain(Window { start: 1, end: 4 }).collect();
    println!("{removed:?} {values:?}");
    let tree = BTreeMap::from([(1u8, 'a'), (2, 'b'), (3, 'c')]);
    println!(
        "{:?}",
        tree.range(TreeWindow { start: 1, end: 3 })
            .map(|(key, value)| (*key, *value))
            .collect::<Vec<_>>()
    );
    let words = BTreeMap::from([
        (String::from("ant"), 1),
        (String::from("bee"), 2),
        (String::from("cat"), 3),
    ]);
    println!(
        "{:?}",
        words
            .range::<str, _>(TextWindow)
            .map(|(key, value)| (key.as_str(), *value))
            .collect::<Vec<_>>()
    );
    let mut deque = VecDeque::from([0, 1, 2, 3, 4]);
    let removed: Vec<_> = deque.drain(Window { start: 1, end: 4 }).collect();
    let mut word = String::from("range");
    let removed_text: String = word.drain(Window { start: 1, end: 4 }).collect();
    println!("{removed:?} {deque:?} {removed_text} {word}");
    let mut spliced = vec![0, 1, 2, 3, 4];
    let removed: Vec<_> = spliced
        .splice(Window { start: 1, end: 4 }, [8, 9])
        .collect();
    println!("{removed:?} {spliced:?}");
}

fn owners() {
    println!(
        "{} {} {} {} {:?}",
        text(5),
        text('c'),
        text("str"),
        owned("text"),
        owned(&[1, 2][..])
    );
    let manual = ManuallyDrop::new(7_i32);
    traits(&manual, &ManuallyDrop::new(9));
    println!("{:?}", copied(&manual));
    let pinned_box = Box::pin(4_i32);
    traits(&pinned_box, &Box::pin(6));
    let pinned_value = 4_i32;
    println!("{}", copied(&Pin::new(&pinned_value)));
    let original = Tally { count: 1 };
    let mut made_copy = owned(&original);
    made_copy.count += 1;
    let mut cloned = original.to_owned();
    cloned.count = 10;
    let tallies = [Tally { count: 3 }];
    let mut gathered = tallies.to_owned();
    gathered[0].count = 4;
    println!("{original:?} {made_copy:?} {cloned:?} {tallies:?} {gathered:?}");
    println!(
        "{:?}",
        ["a", "b"]
            .iter()
            .map(ToString::to_string)
            .collect::<Vec<String>>()
    );
}

pub fn main() {
    markers_and_defaults();
    borrows();
    windows();
    owners();
    iterators::run();
}

pub fn panic_case_array_default() {
    DEFAULT_CALLS.store(0, AtomicOrdering::Relaxed);
    let _: [DefaultBomb; 4] = made();
}
