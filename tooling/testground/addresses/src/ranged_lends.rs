//! Covers: fixtures_addresses::ranged_addresses.
//! Generic code reads where what a range of a tree or a deque lends lies, and where what an
//! operation on two sets lends does, of numbers and of records, against where the collection's own
//! getter says; and what `get_disjoint_mut` of a hash map lends to change.

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet, VecDeque};
use std::ptr;

#[derive(Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Debug)]
struct Label {
    name: String,
    rank: u8,
}

fn label(rank: u8) -> Label {
    Label {
        name: format!("label {rank}"),
        rank,
    }
}

fn lies<Held>(held: &Held) -> usize {
    ptr::from_ref(held).addr()
}

/// How many `lent` lends, and whether each lies where `found` finds it.
fn placed<'held, Held: 'held>(
    lent: impl Iterator<Item = &'held Held>,
    found: impl Fn(&Held) -> Option<&'held Held>,
) -> (usize, bool) {
    lent.fold((0, true), |(count, all), held| {
        let same = found(held).is_some_and(|found| lies(found) == lies(held));
        (count + 1, all && same)
    })
}

fn ranges() {
    let scores: BTreeMap<i64, f64> = (-9..9_i32)
        .map(|key| (i64::from(key), f64::from(key) / 2.0))
        .collect();
    println!(
        "scores {:?} {:?}",
        placed(scores.range(-3..=3).map(|(key, _)| key), |key| {
            scores.get_key_value(key).map(|(held, _)| held)
        }),
        scores.range(..-6)
    );
    let mut labels: BTreeMap<Label, u16> = (0..7).map(|rank| (label(rank), 1)).collect();
    let expected: Vec<usize> = labels
        .range(label(4)..)
        .map(|(_, count)| lies(count))
        .collect();
    let mut changed = Vec::new();
    for (key, count) in labels.range_mut(label(4)..) {
        *count += u16::from(key.rank);
        changed.push(lies(&*count));
    }
    println!(
        "labels {} {:?}",
        changed == expected,
        labels.values().collect::<Vec<_>>()
    );
    let mut ring: VecDeque<Label> = (0..4).map(label).collect();
    ring.rotate_left(1);
    ring.push_front(label(8));
    let ends: Vec<bool> = ring
        .range(1..)
        .rev()
        .zip([4, 3, 2, 1])
        .map(|(held, at)| ring.get(at).is_some_and(|found| lies(found) == lies(held)))
        .collect();
    println!("ring {ends:?} {:?}", ring.range(..=1));
    let numbers: BTreeMap<u8, u64> = (0..4).map(|key| (key, u64::from(key))).collect();
    let row: Vec<u64> = numbers.values().copied().collect();
    let queue: VecDeque<u64> = row.iter().copied().collect();
    println!(
        "numbers {} {} {}",
        numbers
            .values()
            .zip(0..)
            .all(|(value, key)| ptr::from_ref(value).addr() == ptr::from_ref(&numbers[&key]).addr()),
        ptr::from_ref(&row[1]).addr() - ptr::from_ref(&row[0]).addr(),
        ptr::from_ref(&queue[3]).addr() - ptr::from_ref(&queue[1]).addr(),
    );
}

fn operations() {
    let low: BTreeSet<Label> = (0..6).map(label).collect();
    let high: BTreeSet<Label> = (3..9).map(label).collect();
    let either = |held: &Label| low.get(held).or_else(|| high.get(held));
    println!(
        "labels {:?} {:?} {:?} {:?}",
        placed(low.union(&high), either),
        placed(low.intersection(&high), |held| low.get(held)),
        placed(high.difference(&low), |held| high.get(held)),
        placed(low.symmetric_difference(&high), either)
    );
    let odd: HashSet<char> = "acegik".chars().collect();
    let early: HashSet<char> = "abcde".chars().collect();
    println!(
        "letters {:?} {:?} {:?}",
        placed(odd.difference(&early), |held| odd.get(held)),
        placed(early.difference(&odd), |held| early.get(held)),
        placed(odd.intersection(&early), |held| early.get(held))
    );
    println!("total {}", odd.union(&early).count());
}

fn at_once() {
    let mut tallies: HashMap<&str, u32> = HashMap::from([("one", 1), ("two", 2), ("three", 3)]);
    let expected = ["two", "one"].map(|key| tallies.get(key).map(lies));
    let lent = tallies.get_disjoint_mut(["two", "one"]);
    let found = lent.map(|tally| {
        tally.map(|tally| {
            *tally *= 10;
            lies(&*tally)
        })
    });
    println!(
        "tallies {} {} {}",
        found == expected,
        tallies["one"],
        tallies["two"]
    );
}

pub fn main() {
    ranges();
    operations();
    at_once();
}
