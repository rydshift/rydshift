//! The addresses of the references `range` and `range_mut` of a tree and of a deque lend, those of
//! `union`, `intersection`, `difference` and `symmetric_difference` of two sets, and those of the
//! values `get_disjoint_mut` of a hash map lends: each lies where the getter of its collection says
//! the element does, of integers as of records, from either end, and as a clone of the iterator
//! and its `Debug` leave it. The operations of tree sets are those of sets whose lengths and ends
//! make each walk both in step, search one for the other's elements, and compare none.

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet, VecDeque};
use std::ptr;

#[derive(Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Debug)]
struct Cell {
    weight: u32,
    mark: u16,
}

fn cell(weight: u32) -> Cell {
    Cell { weight, mark: 7 }
}

fn trees() {
    let mut map: BTreeMap<u32, u64> = (0..30).map(|key| (key, u64::from(key) * 2)).collect();
    let placed = map
        .range(4..9)
        .rev()
        .all(|(key, value)| ptr::eq(value, &raw const map[key]));
    let keys = map.range(20..).all(|(key, _)| {
        map.get_key_value(key)
            .is_some_and(|(held, _)| ptr::eq(held, key))
    });
    println!("map {placed} {keys} {:?}", map.range(3..5));
    let before: Vec<usize> = map
        .values()
        .map(|value| ptr::from_ref(value).addr())
        .collect();
    let changed: Vec<usize> = map
        .range_mut(10..=12)
        .map(|(_, value)| {
            *value += 1;
            ptr::from_mut(value).addr()
        })
        .collect();
    println!(
        "changed {} {:?}",
        changed[..] == before[10..13],
        map.range(10..=12)
    );
    let records: BTreeMap<Cell, Cell> = (0..8).map(|key| (cell(key), cell(key + 1))).collect();
    println!(
        "records {}",
        records
            .range(cell(2)..cell(6))
            .all(|(key, value)| ptr::eq(value, &raw const records[key]))
    );
    let set: BTreeSet<u32> = (0..30).collect();
    println!(
        "set {} {:?}",
        set.range(5..25)
            .all(|held| set.get(held).is_some_and(|found| ptr::eq(found, held))),
        set.range(27..)
    );
}

fn deques() {
    let mut deque: VecDeque<u32> = (0..5).collect();
    deque.push_front(9);
    let placed = deque
        .range(1..4)
        .enumerate()
        .all(|(at, held)| ptr::eq(held, &raw const deque[at + 1]));
    println!("deque {placed} {:?} {:?}", deque.range(..3), deque.iter());
    let first = ptr::from_ref(&deque[2]).addr();
    let mut changed = deque.range_mut(2..);
    let lent = changed.next().map(|held| ptr::from_mut(held).addr());
    println!("deque changed {} {}", lent == Some(first), changed.len());
}

/// Whether each element `lent` lends lies in `own` or, where that lacks it, in `other`.
fn lies_in<'set>(
    lent: impl Iterator<Item = &'set u32>,
    own: &BTreeSet<u32>,
    other: &BTreeSet<u32>,
) -> (usize, bool) {
    let lent: Vec<&u32> = lent.collect();
    let placed = lent.iter().all(|held| {
        own.get(*held)
            .or_else(|| other.get(*held))
            .is_some_and(|found| ptr::eq(found, *held))
    });
    (lent.len(), placed)
}

fn tree_operations() {
    let own: BTreeSet<u32> = (0..20).collect();
    let step: BTreeSet<u32> = (5..40).step_by(2).collect();
    let few: BTreeSet<u32> = [3, 50].into_iter().collect();
    let many: BTreeSet<u32> = (0..200).collect();
    let past: BTreeSet<u32> = (19..30).collect();
    for other in [&step, &few, &many, &past] {
        println!(
            "tree {:?} {:?} {:?} {:?}",
            lies_in(own.union(other), &own, other),
            lies_in(
                own.intersection(other),
                if own.len() <= other.len() {
                    &own
                } else {
                    other
                },
                &own
            ),
            lies_in(own.difference(other), &own, other),
            lies_in(own.symmetric_difference(other), &own, other),
        );
    }
    println!(
        "searched {:?} {:?}",
        lies_in(few.difference(&many), &few, &many),
        lies_in(few.intersection(&many), &few, &many)
    );
    let mut union = few.union(&past);
    union.next();
    let copy = union.clone();
    println!("cloned {union:?} {:?}", lies_in(copy, &few, &past));
    println!("differs {:?}", few.difference(&past));
}

fn table_operations() {
    let own: HashSet<u32> = (0..10).collect();
    let other: HashSet<u32> = (5..12).collect();
    let within =
        |held: &u32, set: &HashSet<u32>| set.get(held).is_some_and(|found| ptr::eq(found, held));
    println!(
        "table {} {} {} {}",
        own.union(&other)
            .all(|held| within(held, &own) || within(held, &other)),
        own.intersection(&other).all(|held| within(held, &other)),
        own.difference(&other).all(|held| within(held, &own)),
        own.symmetric_difference(&other).count(),
    );
    let records: HashSet<Cell> = (0..4).map(cell).collect();
    let fewer: HashSet<Cell> = (0..2).map(cell).collect();
    println!(
        "records {}",
        records
            .difference(&fewer)
            .all(|held| records.get(held).is_some_and(|found| ptr::eq(found, held)))
    );
}

fn disjoint() {
    let mut map: HashMap<u32, u64> = (0..6).map(|key| (key, u64::from(key))).collect();
    let expected = [1, 9, 4].map(|key| map.get(&key).map(|value| ptr::from_ref(value).addr()));
    let lent = map
        .get_disjoint_mut([&1, &9, &4])
        .map(|value| value.map(|value| ptr::from_mut(value).addr()));
    println!("disjoint {}", lent == expected);
}

pub fn main() {
    trees();
    deques();
    tree_operations();
    table_operations();
    disjoint();
}
