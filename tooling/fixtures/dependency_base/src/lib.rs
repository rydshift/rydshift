//! A library the dependency fixtures reach into. What a dependent uses of it is translated, and
//! what nothing uses is not, whatever it holds: `spawned` cannot be translated, and nothing
//! reaches it, and `first_byte` has a need, which only a build that opts in to WebAssembly can
//! set aside. A build script hands it a value, and a macro it exports names its items through
//! `$crate`. `placed` takes a constant built of parts and a length computed of a const parameter,
//! which only a crate that turns on their features writes.

#![feature(adt_const_params, generic_const_exprs)]
#![expect(
    incomplete_features,
    reason = "a length computed of a const parameter is the case"
)]

pub mod held;
pub mod placed;
pub mod raising;
pub mod references;
pub mod sealed;
pub mod shapes;
pub mod values;

pub static GREETING: &str = "hello";

/// A value whose destructor says it ran.
pub struct Loud(pub u8);

impl Drop for Loud {
    fn drop(&mut self) {
        println!("drop loud {}", self.0);
    }
}

/// A trait a dependent implements for its own types, with a method it provides.
pub trait Describe {
    fn describe(&self) -> String;

    fn shout(&self) -> String {
        self.describe().to_uppercase()
    }
}

/// A trait whose own crate has no tracked implementation method.
pub trait UntrackedName {
    fn untracked_name(&self) -> u8;
}

/// Calls `UntrackedName` through a bound in the trait's crate.
pub fn untracked_name_of<T: UntrackedName>(value: &T) -> u8 {
    value.untracked_name()
}

/// The largest of `items`, of whatever type can be compared.
pub fn largest<T: PartialOrd + Copy>(items: &[T]) -> Option<T> {
    let mut largest = *items.first()?;
    for item in items {
        if *item > largest {
            largest = *item;
        }
    }
    Some(largest)
}

/// `items` in order, of equal ones the first first: sorted as pairs of an item and its position,
/// which a caller hands the layout of.
pub fn ranked<T: Ord>(items: Vec<T>) -> Vec<T> {
    let mut pairs: Vec<(T, usize)> = items.into_iter().zip(0..).collect();
    pairs.sort_unstable();
    pairs.into_iter().map(|(item, _)| item).collect()
}

/// Sorts pairs of a key and a callback by their keys, equal keys in the order they came: a
/// caller hands the layout of the pairs, whose callbacks are trait objects.
pub fn by_key<T: Ord>(mut items: Vec<(T, Box<dyn Fn() -> u8>)>) -> Vec<(T, Box<dyn Fn() -> u8>)> {
    items.sort_by(|left, right| left.0.cmp(&right.0));
    items
}

/// An iterator that can look at its next item without taking it, holding what it looked at.
pub struct Peeking<I: Iterator> {
    inner: I,
    peeked: Option<Option<I::Item>>,
}

impl<I: Iterator> Peeking<I> {
    pub fn new(inner: I) -> Self {
        Peeking {
            inner,
            peeked: None,
        }
    }

    pub fn peek(&mut self) -> Option<&I::Item> {
        let inner = &mut self.inner;
        self.peeked.get_or_insert_with(|| inner.next()).as_ref()
    }
}

impl<I: Iterator> Iterator for Peeking<I> {
    type Item = I::Item;

    fn next(&mut self) -> Option<I::Item> {
        match self.peeked.take() {
            Some(peeked) => peeked,
            None => self.inner.next(),
        }
    }
}

pub async fn doubled(value: u32) -> u32 {
    value * 2
}

pub fn checked_divide(left: u32, right: u32) -> u32 {
    left / right
}

#[derive(Default)]
pub struct Counter {
    count: u32,
}

impl Counter {
    pub fn new() -> Counter {
        Counter::default()
    }

    pub fn bump(&mut self) -> u32 {
        self.count += 1;
        self.count
    }
}

/// What the build script handed the crate.
pub fn built() -> &'static str {
    env!("FIXTURES_BASE_BUILT")
}

/// A `Loud` of `value`, named through the crate the macro is exported from.
#[macro_export]
macro_rules! loud {
    ($value:expr) => {
        $crate::Loud($crate::widened($value))
    };
}

/// `value` as a byte, through a helper the crate keeps private.
pub fn widened<T: Into<u64>>(value: T) -> u8 {
    narrowed(value.into())
}

fn narrowed(value: u64) -> u8 {
    u8::try_from(value % 256).unwrap_or(0)
}

/// The sum of `items` widened, through a private generic helper.
pub fn total<T: Copy + Into<u64>>(items: &[T]) -> u64 {
    items.iter().map(|item| widen(*item)).sum()
}

fn widen<T: Into<u64>>(value: T) -> u64 {
    value.into()
}

/// The first byte of `bytes`, read as an `i8` through a raw pointer cast to one.
pub fn first_byte(bytes: &[u8]) -> u8 {
    match bytes.first() {
        // SAFETY: the pointer is made from a reference to the byte, and an `i8` is a byte too.
        Some(first) => unsafe { *(std::ptr::from_ref(first) as *const i8) }.cast_unsigned(),
        None => 0,
    }
}

/// Nothing a dependent reaches uses this, and it cannot be translated: it is never generated.
pub fn spawned() -> u32 {
    std::thread::spawn(|| 1).join().unwrap_or(0)
}
