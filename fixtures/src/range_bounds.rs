//! `ops::Bound` and `RangeBounds`: ranges given by a pair of bounds, the ends of every range, and
//! generic code that takes any range, the crate's own included.

use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::ops::{Bound, RangeBounds};

fn described(bound: Bound<&u8>) -> String {
    match bound {
        Bound::Included(value) => format!("from {value}"),
        Bound::Excluded(value) => format!("after {value}"),
        Bound::Unbounded => "open".to_string(),
    }
}

fn ends<R: RangeBounds<u8>>(range: &R) -> (String, String) {
    (described(range.start_bound()), described(range.end_bound()))
}

fn holds<R: RangeBounds<u8>>(range: R, value: u8) -> bool {
    range.contains(&value)
}

fn holds_index<R: RangeBounds<usize>>(range: R, value: usize) -> bool {
    range.contains(&value)
}

fn drained<R: RangeBounds<usize>>(mut values: Vec<u8>, range: R) -> (Vec<u8>, Vec<u8>) {
    let taken: Vec<u8> = values.drain(range).collect();
    (taken, values)
}

/// A range of the crate's: every even value up to its limit.
struct UpTo(usize);

impl RangeBounds<usize> for UpTo {
    fn start_bound(&self) -> Bound<&usize> {
        Bound::Unbounded
    }

    fn end_bound(&self) -> Bound<&usize> {
        Bound::Included(&self.0)
    }

    fn contains<Item>(&self, _item: &Item) -> bool
    where
        usize: PartialOrd<Item>,
        Item: ?Sized + PartialOrd<usize>,
    {
        false
    }
}

fn values() -> Vec<u8> {
    vec![10, 20, 30, 40, 50]
}

pub fn main() {
    let start: Bound<u8> = Bound::Excluded(2);
    let copy = start;
    println!(
        "{start:?} {:?} {:?}",
        Bound::Included(3u8),
        Bound::<u8>::Unbounded
    );
    println!("{} {}", start == copy, start == Bound::Included(2));
    println!(
        "{:?} {:?}",
        start.map(|value| value * 10),
        start.as_ref().cloned()
    );
    println!("{:?} {:?}", ends(&(1..4)), ends(&(..=7)));
    println!(
        "{:?} {:?}",
        ends(&(Bound::Excluded(1), Bound::Unbounded)),
        ends(&(3..))
    );
    let pair = (Bound::Excluded(1u8), Bound::Included(4u8));
    println!("{} {} {}", holds(pair, 1), holds(pair, 4), holds(2..=2, 2));
    println!("custom contains = {}", holds_index(UpTo(4), 2));
    println!(
        "{} {}",
        pair.contains(&2),
        (Bound::Unbounded, Bound::Excluded(3u8)).contains(&3)
    );
    println!("{:?}", &values()[(Bound::Excluded(0), Bound::Included(2))]);
    println!("{:?}", values().get((Bound::Included(4), Bound::Unbounded)));
    println!(
        "{:?}",
        values().get((Bound::Excluded(4), Bound::Excluded(9)))
    );
    println!(
        "{:?}",
        drained(values(), (Bound::Included(1), Bound::Excluded(3)))
    );
    println!(
        "{:?} {:?}",
        drained(values(), 3..),
        drained(values(), UpTo(1))
    );
    let mut spliced = values();
    let removed: Vec<u8> = spliced
        .splice((Bound::Excluded(0), Bound::Excluded(2)), [7, 8, 9])
        .collect();
    println!("{removed:?} {spliced:?}");
    let mut deque = VecDeque::from(values());
    println!(
        "{:?} {deque:?}",
        deque
            .drain((Bound::Unbounded, Bound::Included(1)))
            .collect::<Vec<_>>()
    );
    let mut text = String::from("héllo");
    let taken: String = text.drain((Bound::Excluded(2), Bound::Unbounded)).collect();
    println!(
        "{taken:?} {text:?} {:?}",
        &"héllo"[(Bound::Included(1), Bound::Excluded(3))]
    );
    let map: BTreeMap<u8, char> = [(1, 'a'), (2, 'b'), (3, 'c'), (4, 'd')]
        .into_iter()
        .collect();
    println!(
        "{:?}",
        map.range((Bound::Excluded(1), Bound::Included(3)))
            .collect::<Vec<_>>()
    );
    println!(
        "{:?}",
        map.range((Bound::Excluded(2), Bound::Unbounded))
            .collect::<Vec<_>>()
    );
    let set: BTreeSet<u8> = (1..=6).collect();
    println!(
        "{:?}",
        set.range((Bound::Excluded(4), Bound::Excluded(6)))
            .collect::<Vec<_>>()
    );
    println!("{:?}", map.range(UpToKey(2)).collect::<Vec<_>>());
}

/// A range of keys of the crate's: every key up to its limit.
struct UpToKey(u8);

impl RangeBounds<u8> for UpToKey {
    fn start_bound(&self) -> Bound<&u8> {
        Bound::Unbounded
    }

    fn end_bound(&self) -> Bound<&u8> {
        Bound::Included(&self.0)
    }
}

pub fn panic_case_pair_end_past_length() {
    let _ = &values()[(Bound::Excluded(1), Bound::Excluded(9))];
}

pub fn panic_case_pair_start_past_end() {
    let _ = &values()[(Bound::Excluded(3), Bound::Excluded(3))];
}

pub fn panic_case_pair_drain_start_past_length() {
    let _ = values().drain((Bound::Included(7), Bound::Included(4)));
}

pub fn panic_case_tree_equal_excluded() {
    let map: BTreeMap<u8, u8> = [(1, 1)].into_iter().collect();
    let _ = map.range((Bound::Excluded(1), Bound::Excluded(1)));
}

pub fn panic_case_tree_start_past_end() {
    let set: BTreeSet<u8> = [1].into_iter().collect();
    let _ = set.range((Bound::Excluded(3), Bound::Included(2)));
}
