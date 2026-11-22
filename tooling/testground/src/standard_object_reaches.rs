//! Covers: fixtures::std_object_reaches.
//! Trait objects of traits whose supertraits are an order, a double-ended iterator and an
//! exact-size one, each called through the object, handed to generic code and upcast; upcasts
//! between the standard library's objects, through a trait of the crate's and of their own; and
//! objects of `BuildHasher` and `IntoIterator` handed to generic code.

use std::borrow::{Borrow, BorrowMut};
use std::cmp::Ordering;
use std::collections::hash_map::DefaultHasher;
use std::hash::{BuildHasher, BuildHasherDefault, Hash, Hasher};
use std::io::{self, BufRead, Read};
use std::ops::{Deref, DerefMut};

/// What orders itself against a byte.
trait Ranked: PartialOrd<u8> {
    fn rank(&self) -> u8;
}

impl Ranked for u8 {
    fn rank(&self) -> u8 {
        *self
    }
}

fn below<T: PartialOrd<u8> + ?Sized>(value: &T, other: u8) -> (bool, Option<Ordering>, bool) {
    (*value < other, value.partial_cmp(&other), *value == other)
}

fn orders() {
    let ranked: &dyn Ranked = &4_u8;
    println!(
        "{} {} {} {:?}",
        *ranked < 5,
        *ranked >= 4,
        *ranked == 4,
        ranked.partial_cmp(&3)
    );
    println!("{:?} {}", below(ranked, 9), ranked.rank());
    let order: &dyn PartialOrd<u8> = ranked;
    println!("{}", *order > 1);
    let equal: &dyn PartialEq<u8> = order;
    println!("{}", *equal == 4);
    let through: &dyn PartialEq<u8> = ranked;
    println!("{}", *through != 4);
}

/// What is stepped from either end and knows how much is left.
trait Ends: DoubleEndedIterator<Item = u8> + ExactSizeIterator {
    fn label(&self) -> char;
}

impl Ends for std::vec::IntoIter<u8> {
    fn label(&self) -> char {
        'v'
    }
}

/// What is stepped from the back.
trait Back: DoubleEndedIterator<Item = u8> {}

impl Back for std::ops::Range<u8> {}

fn from_back<I: DoubleEndedIterator<Item = u8> + ?Sized>(
    items: &mut I,
) -> (Option<u8>, Option<u8>) {
    (items.next_back(), items.nth_back(1))
}

fn measured<I: ExactSizeIterator + ?Sized>(items: &I) -> usize {
    items.len()
}

fn iterators() {
    let mut ends: Box<dyn Ends> = Box::new(vec![1_u8, 2, 3, 4, 5, 6, 7].into_iter());
    println!(
        "{:?} {:?} {} {}",
        ends.next(),
        ends.next_back(),
        ends.len(),
        ends.label()
    );
    println!("{:?} {}", from_back(&mut *ends), measured(&*ends));
    let mut range = 0_u8..8;
    let back: &mut dyn Back = &mut range;
    println!("{:?} {:?}", back.next_back(), back.next());
    println!("{:?}", from_back(back));
    let upcast: &mut dyn DoubleEndedIterator<Item = u8> = back;
    println!("{:?}", upcast.next_back());
    println!("{range:?}");
}

/// What lines are read from.
trait Lines: BufRead {}

impl Lines for io::Cursor<Vec<u8>> {}

/// What points at a number it lends to be changed.
trait HandleMut: DerefMut<Target = u16> {}

impl HandleMut for Box<u16> {}

/// What lends a byte to be changed.
trait Slot: BorrowMut<u8> {}

impl Slot for u8 {}

fn upcasts() {
    let mut cursor = io::Cursor::new(b"abc".to_vec());
    let lines: &mut dyn Lines = &mut cursor;
    let reader: &mut dyn Read = lines;
    let mut buffer = [0_u8; 2];
    let count = reader.read(&mut buffer).ok();
    println!("{count:?} {buffer:?}");
    let held = Box::new(5_u16);
    let handle: &dyn HandleMut = &held;
    let viewed: &dyn Deref<Target = u16> = handle;
    println!("{}", **viewed);
    let mut byte = 2_u8;
    let slot: &mut dyn Slot = &mut byte;
    let borrowed: &dyn Borrow<u8> = slot;
    println!("{}", Borrow::<u8>::borrow(borrowed));
    let buffered: Box<dyn BufRead> = Box::new(io::Cursor::new(b"xyz".to_vec()));
    let mut plain: Box<dyn Read> = buffered;
    let mut rest = String::new();
    println!("{:?} {rest}", plain.read_to_string(&mut rest).ok());
}

#[expect(
    clippy::manual_hash_one,
    reason = "the state is unsized, which `hash_one` does not take"
)]
fn hashed_by<S: BuildHasher + ?Sized>(state: &S) -> u64 {
    let mut hasher = state.build_hasher();
    7_u32.hash(&mut hasher);
    hasher.finish()
}

fn iterable<T: IntoIterator + ?Sized>(value: &T) -> usize {
    std::mem::size_of_val(value)
}

fn held_objects() {
    let state = BuildHasherDefault::<DefaultHasher>::default();
    let building: &dyn BuildHasher<Hasher = DefaultHasher> = &state;
    println!(
        "{} {}",
        hashed_by(building) == hashed_by(&state),
        building.build_hasher().finish()
    );
    let values = vec![1_u8, 2];
    let iterating: &dyn IntoIterator<Item = u8, IntoIter = std::vec::IntoIter<u8>> = &values;
    println!("{}", iterable(iterating));
}

pub fn main() {
    orders();
    iterators();
    upcasts();
    held_objects();
}
