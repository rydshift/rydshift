//! A generic function that sorts values of a type built from its type parameters is handed that
//! type's layout by its caller, so it sorts as Rust's instance for that type does: through a
//! function that forwards its own, an inherent method of a generic type, a closure inside one,
//! the record of a trait's impl, a method a trait provides, a trait object and a function used
//! as a value.

use std::cmp::{Ordering, Reverse};
use std::collections::BTreeSet;

/// Says which of its values it compares.
#[derive(Debug, PartialEq, Eq)]
struct Loud(u32);

/// Pairs sorted through a generic function taken as a value.
type LoudPairs = Vec<(Loud, u8)>;

impl PartialOrd for Loud {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }

    fn lt(&self, other: &Self) -> bool {
        println!("lt {} {}", self.0, other.0);
        self.0 < other.0
    }
}

impl Ord for Loud {
    fn cmp(&self, other: &Self) -> Ordering {
        self.0.cmp(&other.0)
    }
}

fn sorted<T: Ord>(mut values: Vec<T>) -> Vec<T> {
    values.sort();
    values
}

fn forwarded<T: Ord>(values: Vec<T>) -> Vec<T> {
    sorted(values)
}

fn unstable<T: Ord>(values: &mut [T]) {
    values.sort_unstable();
}

fn by_key<T, K: Ord>(values: &mut [T], key: impl FnMut(&T) -> K) {
    values.sort_unstable_by_key(key);
}

fn through_closure<T: Ord + Clone>(values: &[T]) -> Vec<T> {
    let sort = |mut copy: Vec<T>| {
        copy.sort_unstable();
        copy
    };
    sort(values.to_vec())
}

struct Stack<T> {
    items: Vec<T>,
}

impl<T: Ord> Stack<T> {
    fn arrange(&mut self) {
        self.items.sort_unstable();
    }
}

/// Pairs each value with its position, sorts the pairs, and keeps the values.
fn sorted_pairs<T: Ord>(values: Vec<T>) -> Vec<T> {
    let mut pairs: Vec<(T, u32)> = values.into_iter().zip(0..).collect();
    pairs.sort_unstable();
    pairs.into_iter().map(|(value, _)| value).collect()
}

/// Sorts through a function that sorts what it is given: here pairs built from `T`.
fn sorted_through<T: Ord>(values: Vec<T>) -> Vec<(T, usize)> {
    sorted(values.into_iter().zip(0..).collect())
}

fn sorted_options<T: Ord>(values: Vec<Option<T>>) -> Vec<Option<T>> {
    let mut values = values;
    values.select_nth_unstable(0);
    values.sort();
    values
}

fn sorted_references<T: Ord>(values: &[T]) -> Vec<&T> {
    let mut references: Vec<&T> = values.iter().collect();
    references.sort_unstable_by_key(|value| Reverse(*value));
    references
}

fn cached<T, K: Ord>(values: &mut [T], key: impl FnMut(&T) -> K) {
    values.sort_by_cached_key(key);
}

fn tree<T: Ord>(values: Vec<T>) -> BTreeSet<T> {
    values.into_iter().collect()
}

/// Calls itself at the same types until `depth` runs out.
fn halves<T: Ord>(values: &mut [T], depth: u32) {
    values.sort_unstable();
    if depth > 0 {
        let middle = values.len() / 2;
        halves(&mut values[..middle], depth - 1);
    }
}

trait Arrange {
    fn arrange(&mut self);
}

impl<T: Ord> Arrange for Vec<T> {
    fn arrange(&mut self) {
        self.sort_unstable();
    }
}

impl<T: Ord, U: Ord> Arrange for (Vec<T>, Vec<(U, T)>) {
    fn arrange(&mut self) {
        self.0.sort();
        self.1.sort_unstable();
    }
}

fn arrange_twice<A: Arrange>(arranged: &mut A) {
    arranged.arrange();
    arranged.arrange();
}

trait Ranked: Ord + Sized {
    fn ranked(mut items: Vec<Self>) -> Vec<Self> {
        items.sort_unstable();
        items
    }
}

impl Ranked for Loud {}

impl<T: Ord> Ranked for Option<T> {}

fn rank<R: Ranked>(items: Vec<R>) -> Vec<R> {
    R::ranked(items)
}

fn scrambled(count: u32) -> Vec<u32> {
    (0..count)
        .map(|index| index.wrapping_mul(2_654_435_761) % 37)
        .collect()
}

pub fn main() {
    println!("{:?}", sorted(scrambled(30)));
    println!(
        "{:?}",
        forwarded(scrambled(5).into_iter().map(Loud).collect())
    );
    let mut pairs: Vec<(u32, char)> = (0..40)
        .map(|index| {
            (
                index % 3,
                char::from(b'a' + u8::try_from(index % 26).unwrap_or(0)),
            )
        })
        .collect();
    by_key(&mut pairs, |pair| pair.0);
    println!("{pairs:?}");
    let mut wide: Vec<[u64; 13]> = scrambled(30)
        .into_iter()
        .map(|value| {
            [
                u64::from(value),
                u64::from(value % 4),
                0,
                0,
                0,
                0,
                0,
                0,
                0,
                0,
                0,
                0,
                0,
            ]
        })
        .collect();
    let mut calls = 0;
    wide.sort_unstable_by(|left, right| {
        calls += 1;
        left[1].cmp(&right[1])
    });
    unstable(&mut wide);
    println!(
        "{calls} {:?}",
        wide.iter().map(|value| value[0]).collect::<Vec<u64>>()
    );
    println!("{:?}", through_closure(&scrambled(25)));
    let mut stack = Stack {
        items: scrambled(24).into_iter().map(Loud).collect(),
    };
    stack.arrange();
    println!("{:?}", stack.items.first());
    let loud = |count: u32| {
        scrambled(count)
            .into_iter()
            .map(Loud)
            .collect::<Vec<Loud>>()
    };
    println!("{:?}", sorted_pairs(loud(6)));
    println!("{:?}", sorted_through(loud(5)));
    println!(
        "{:?}",
        sorted_options(loud(5).into_iter().map(Some).chain([None]).collect())
    );
    let referenced = loud(6);
    println!("{:?}", sorted_references(&referenced));
    let mut keyed = loud(30);
    cached(&mut keyed, |value| Reverse(value.0 % 7));
    println!(
        "{:?}",
        keyed.iter().map(|value| value.0).collect::<Vec<u32>>()
    );
    println!("{:?}", tree(loud(5)));
    let mut halved = scrambled(40);
    halves(&mut halved, 3);
    println!("{halved:?}");
    let mut arranged = loud(5);
    arrange_twice(&mut arranged);
    println!("{arranged:?}");
    let mut both = (
        scrambled(20),
        scrambled(9)
            .into_iter()
            .map(|value| (Loud(value % 3), value))
            .collect(),
    );
    arrange_twice(&mut both);
    println!("{:?} {:?}", both.0, both.1);
    let mut objects: Vec<Box<dyn Arrange>> = vec![Box::new(loud(4)), Box::new(scrambled(12))];
    for object in &mut objects {
        object.arrange();
    }
    println!("{:?}", rank(loud(5)));
    println!("{:?}", rank(vec![Some(3), None, Some(1)]));
    let sort: fn(LoudPairs) -> LoudPairs = sorted;
    println!("{:?}", sort(vec![(Loud(2), 1), (Loud(1), 2), (Loud(2), 0)]));
    println!(
        "{:?}",
        [scrambled(4), scrambled(6)]
            .into_iter()
            .map(sorted)
            .collect::<Vec<_>>()
    );
}
