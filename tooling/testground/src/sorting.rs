//! Covers: fixtures::sort_order, fixtures::generic_sorts, fixtures::sort_layout.
//! Rust's sorts compare in an order of their own, chosen by the type's layout, which a
//! comparison that says so shows: stable and unstable, by key, cached, selection, `is_sorted`;
//! guards that leave the slice whole when a comparison panics. Generic code that sorts a type
//! built from its parameters is handed that type's layout through every route (a forwarding
//! function, an inherent method, a closure, a trait's impl and default, a trait object, a
//! function value), and a destructor sorts by the layout captured when its value was built.

use std::cell::Cell;
use std::cmp::{Ordering, Reverse};
use std::collections::BTreeSet;
use std::fmt::Debug;

use crate::kit::Tick;

/// Ordered by its value, saying so whenever it is compared, by whichever method.
#[derive(Debug, Eq, PartialEq)]
struct Compared(u32);

impl PartialOrd for Compared {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }

    fn lt(&self, other: &Self) -> bool {
        println!("lt {} {}", self.0, other.0);
        self.0 < other.0
    }

    fn le(&self, other: &Self) -> bool {
        println!("le {} {}", self.0, other.0);
        self.0 <= other.0
    }
}

impl Ord for Compared {
    fn cmp(&self, other: &Self) -> Ordering {
        println!("cmp {} {}", self.0, other.0);
        self.0.cmp(&other.0)
    }
}

/// A key with a destructor.
#[derive(Eq, Ord, PartialEq, PartialOrd)]
struct Key(u32);

impl Drop for Key {
    fn drop(&mut self) {
        println!("drop key {}", self.0);
    }
}

/// A type with no size, whose comparisons a sort never makes.
#[derive(Eq, PartialEq)]
struct Nothing;

impl PartialOrd for Nothing {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Nothing {
    fn cmp(&self, _other: &Self) -> Ordering {
        println!("compared nothing");
        Ordering::Equal
    }
}

/// Sorts what it holds as it drops, by the layout captured when it was built.
struct Sorted<T: Debug + Ord>(Vec<T>);

impl<T: Debug + Ord> Drop for Sorted<T> {
    fn drop(&mut self) {
        self.0.sort();
        println!("{:?}", self.0);
    }
}

fn scrambled(count: u32, modulus: u32) -> Vec<u32> {
    (0..count)
        .map(|index| index.wrapping_mul(2_654_435_761) % modulus)
        .collect()
}

fn compared(count: u32, modulus: u32) -> Vec<Compared> {
    scrambled(count, modulus)
        .into_iter()
        .map(Compared)
        .collect()
}

fn pairs() -> Vec<(u32, char)> {
    (0..40)
        .map(|index| {
            (
                index % 3,
                char::from(b'a' + u8::try_from(index % 26).unwrap_or(0)),
            )
        })
        .collect()
}

fn orders() {
    let mut values = compared(6, 97);
    values.sort();
    println!("{values:?}");
    let mut values = compared(24, 97);
    values.sort_unstable();
    println!("{values:?}");
    let mut by_key = pairs();
    by_key.sort_unstable_by_key(|pair| pair.0);
    let mut by = pairs();
    by.sort_unstable_by(|left, right| right.0.cmp(&left.0).then(left.1.cmp(&right.1)));
    let mut stable = pairs();
    stable.sort_by_key(|pair| pair.0);
    println!("{by_key:?} {by:?} {stable:?}");
    let mut calls = 0;
    let mut counted = scrambled(300, 97);
    counted.sort_by(|left, right| {
        calls += 1;
        left.cmp(right)
    });
    println!("stable {calls} comparisons, {:?}", &counted[..10]);
    calls = 0;
    let mut counted = scrambled(300, 97);
    counted.sort_unstable_by(|left, right| {
        calls += 1;
        left.cmp(right)
    });
    println!("unstable {calls} comparisons, {:?}", &counted[..10]);
    let mut wide: Vec<[u64; 13]> = scrambled(50, 97)
        .into_iter()
        .map(|value| [u64::from(value); 13])
        .collect();
    calls = 0;
    wide.sort_unstable_by(|left, right| {
        calls += 1;
        left[0].cmp(&right[0])
    });
    let mut cells: Vec<Cell<u32>> = scrambled(30, 97).into_iter().map(Cell::new).collect();
    let mut cell_calls = 0;
    cells.sort_by(|left, right| {
        cell_calls += 1;
        left.get().cmp(&right.get())
    });
    println!("wide {calls} cells {cell_calls} first {}", cells[0].get());
    let mut nothing = [Nothing, Nothing, Nothing];
    nothing.sort();
    nothing.sort_unstable();
    let mut keyed: Vec<u32> = vec![3, 1, 2];
    keyed.sort_by_key(|value| Key(*value));
    let mut cached: Vec<u32> = vec![3, 1, 2, 1];
    cached.sort_by_cached_key(|value| Key(*value));
    println!("{keyed:?} {cached:?}");
    let mut selected = scrambled(30, 97);
    let (before, nth, after) = selected.select_nth_unstable(12);
    println!("{} {nth} {}", before.len(), after.len());
    let mut selected = pairs();
    let (_, nth, _) = selected.select_nth_unstable_by_key(20, |pair| pair.0);
    println!("{nth:?}");
    *nth = (9, 'z');
    println!("{:?}", &selected[18..23]);
    let mut values: Vec<Compared> = (0..4).map(Compared).collect();
    values.select_nth_unstable_by(1, |left, right| right.0.cmp(&left.0));
    println!("{values:?}");
    let checked: Vec<Compared> = (0..40)
        .map(|index| Compared(if index == 3 { 0 } else { index }))
        .collect();
    println!("{} {}", checked.is_sorted(), checked.iter().is_sorted());
    println!(
        "{} {}",
        [1, 2, 2, 5].is_sorted_by(|left, right| left < right),
        [4, 2, 1].iter().is_sorted_by(|left, right| left >= right)
    );
    println!(
        "{} {}",
        ["a", "bb", "ccc"].is_sorted_by_key(|text| text.len()),
        [3_u32, 1, 2].iter().is_sorted_by_key(|value| Key(*value))
    );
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

fn sorted_pairs<T: Ord>(values: Vec<T>) -> Vec<T> {
    let mut pairs: Vec<(T, u32)> = values.into_iter().zip(0..).collect();
    pairs.sort_unstable();
    pairs.into_iter().map(|(value, _)| value).collect()
}

fn sorted_through<T: Ord>(values: Vec<T>) -> Vec<(T, usize)> {
    sorted(values.into_iter().zip(0..).collect())
}

fn sorted_options<T: Ord>(mut values: Vec<Option<T>>) -> Vec<Option<T>> {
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

impl Ranked for Compared {}

impl<T: Ord> Ranked for Option<T> {}

fn rank<R: Ranked>(items: Vec<R>) -> Vec<R> {
    R::ranked(items)
}

type ComparedPairs = Vec<(Compared, u8)>;

fn generic() {
    println!(
        "{:?} {:?}",
        sorted(scrambled(30, 37)),
        forwarded(compared(5, 37))
    );
    let mut keyed = pairs();
    by_key(&mut keyed, |pair| pair.0);
    println!("{keyed:?}");
    let mut wide: Vec<[u64; 13]> = scrambled(30, 37)
        .into_iter()
        .map(|value| {
            let mut row = [0; 13];
            row[0] = u64::from(value);
            row[1] = u64::from(value % 4);
            row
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
    let mut stack = Stack {
        items: compared(24, 37),
    };
    stack.arrange();
    println!(
        "{:?} {:?}",
        through_closure(&scrambled(25, 37)),
        stack.items.first()
    );
    println!(
        "{:?} {:?}",
        sorted_pairs(compared(6, 37)),
        sorted_through(compared(5, 37))
    );
    println!(
        "{:?}",
        sorted_options(
            compared(5, 37)
                .into_iter()
                .map(Some)
                .chain([None])
                .collect()
        )
    );
    let referenced = compared(6, 37);
    println!("{:?}", sorted_references(&referenced));
    let mut keyed = compared(30, 37);
    cached(&mut keyed, |value| Reverse(value.0 % 7));
    println!(
        "{:?} {:?}",
        keyed.iter().map(|value| value.0).collect::<Vec<u32>>(),
        tree(compared(5, 37))
    );
    let mut halved = scrambled(40, 37);
    halves(&mut halved, 3);
    let mut arranged = compared(5, 37);
    arrange_twice(&mut arranged);
    println!("{halved:?} {arranged:?}");
    let mut both = (
        scrambled(20, 37),
        scrambled(9, 37)
            .into_iter()
            .map(|value| (Compared(value % 3), value))
            .collect(),
    );
    arrange_twice(&mut both);
    println!("{:?} {:?}", both.0, both.1);
    let mut objects: Vec<Box<dyn Arrange>> =
        vec![Box::new(compared(4, 37)), Box::new(scrambled(12, 37))];
    for object in &mut objects {
        object.arrange();
    }
    println!(
        "{:?} {:?}",
        rank(compared(5, 37)),
        rank(vec![Some(3), None, Some(1)])
    );
    let sort: fn(ComparedPairs) -> ComparedPairs = sorted;
    println!(
        "{:?}",
        sort(vec![(Compared(2), 1), (Compared(1), 2), (Compared(2), 0)])
    );
    println!(
        "{:?}",
        [scrambled(4, 37), scrambled(6, 37)]
            .into_iter()
            .map(sorted)
            .collect::<Vec<_>>()
    );
    let _sorted = Sorted(vec![3_u8, 1, 2]);
}

pub fn main() {
    orders();
    generic();
}

/// The comparison panics partway: the slice holds every element, where the sort's guards put
/// them, and the elements drop in that order.
pub fn panic_case_stable_comparison() {
    let mut values: Vec<Tick> = scrambled(40, 97)
        .into_iter()
        .map(|value| Tick(u8::try_from(value).unwrap_or(0)))
        .collect();
    let mut calls = 0;
    values.sort_by(|left, right| {
        calls += 1;
        if calls == 70 {
            panic!("comparison {calls}");
        }
        left.0.cmp(&right.0)
    });
}

pub fn panic_case_unstable_comparison() {
    let mut values: Vec<Tick> = scrambled(40, 97)
        .into_iter()
        .map(|value| Tick(u8::try_from(value).unwrap_or(0)))
        .collect();
    let mut calls = 0;
    values.sort_unstable_by(|left, right| {
        calls += 1;
        if calls == 90 {
            panic!("comparison {calls}");
        }
        left.0.cmp(&right.0)
    });
}

/// A comparison that is no order at all: the merge finds the halves do not fit together.
pub fn panic_case_no_total_order() {
    let mut values: Vec<u32> = scrambled(40, 97);
    let mut flip = false;
    values.sort_by(|_, _| {
        flip = !flip;
        if flip {
            Ordering::Less
        } else {
            Ordering::Greater
        }
    });
    println!("{values:?}");
}

pub fn panic_case_select_past_the_end() {
    let mut values = [1, 2, 3];
    values.select_nth_unstable(5);
}

/// The key function panics while keys are cached: those made so far drop in order.
pub fn panic_case_cached_key() {
    let mut values: Vec<u32> = vec![4, 2, 9, 1];
    values.sort_by_cached_key(|value| {
        if *value == 9 {
            panic!("no key for 9");
        }
        Key(*value)
    });
}
