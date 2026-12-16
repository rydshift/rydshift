//! Covers: fixtures::collections_extract_if.
//! `extract_if` of a `LinkedList`, a `HashMap`, a `HashSet`, a `BTreeMap` and a `BTreeSet`: what
//! the closure picks taken out as the iterator steps, what it leaves, an iterator dropped before
//! its end, hints and `Debug`, a tree's range and the comparisons of its end, values with
//! destructors, closures that track their caller, and a closure that panics.

use std::cmp::Ordering;
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet, LinkedList};
use std::panic::Location;

#[derive(Debug)]
struct Loud(&'static str);

impl Drop for Loud {
    fn drop(&mut self) {
        println!("dropped {}", self.0);
    }
}

/// A key whose order says where the tree's walk compares it with the end of its range.
#[derive(Debug, PartialEq, Eq)]
struct Key(u8);

impl PartialOrd for Key {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }

    #[track_caller]
    fn lt(&self, other: &Self) -> bool {
        println!("lt {} {} at {}", self.0, other.0, Location::caller());
        self.0 < other.0
    }

    #[track_caller]
    fn le(&self, other: &Self) -> bool {
        println!("le {} {} at {}", self.0, other.0, Location::caller());
        self.0 <= other.0
    }
}

impl Ord for Key {
    fn cmp(&self, other: &Self) -> Ordering {
        self.0.cmp(&other.0)
    }
}

fn lists() {
    let mut list: LinkedList<u32> = (1..=8).collect();
    let mut picked = list.extract_if(|value| {
        *value *= 10;
        *value % 20 == 0
    });
    println!("{:?}", picked.size_hint());
    println!("{:?}", picked.next());
    println!("{picked:?}");
    println!("{:?}", picked.size_hint());
    drop(picked);
    println!("{list:?}");
    let mut words: LinkedList<Loud> = [Loud("a"), Loud("bb"), Loud("c")].into_iter().collect();
    let long: Vec<Loud> = words.extract_if(|word| word.0.len() > 1).collect();
    println!("{long:?} {words:?}");
    drop(long);
    let mut strings: LinkedList<String> = ["x", "yy"].into_iter().map(String::from).collect();
    let taken: Vec<String> = strings
        .extract_if(|word| {
            word.push('!');
            word.len() == 2
        })
        .collect();
    println!("{taken:?} {strings:?}");
}

fn hashed() {
    let mut map: HashMap<u8, String> = (1..=6).map(|key| (key, key.to_string())).collect();
    let mut odd: Vec<(u8, String)> = map
        .extract_if(|key, value| {
            value.push('!');
            key % 2 == 1
        })
        .collect();
    odd.sort();
    let mut kept: Vec<(&u8, &String)> = map.iter().collect();
    kept.sort();
    println!("{odd:?} {kept:?}");
    let mut picked = map.extract_if(|_, _| false);
    println!("{picked:?} {:?}", picked.size_hint().0);
    println!("{:?}", picked.next());
    let mut set: HashSet<u8> = (1..=6).collect();
    let mut small: Vec<u8> = set.extract_if(|value| *value < 4).collect();
    small.sort_unstable();
    let mut rest: Vec<u8> = set.into_iter().collect();
    rest.sort_unstable();
    println!("{small:?} {rest:?}");
    let mut owned: HashMap<u8, Loud> = HashMap::from([(1, Loud("one")), (2, Loud("two"))]);
    let taken: Vec<(u8, Loud)> = owned.extract_if(|key, _| *key == 2).collect();
    println!("{taken:?} {}", owned.len());
}

fn trees() {
    let mut map: BTreeMap<u8, u8> = (1..=10).map(|key| (key, key * 10)).collect();
    let mut picked = map.extract_if(3..8, |key, value| {
        *value += 1;
        key % 2 == 0
    });
    println!("{:?}", picked.size_hint());
    println!("{picked:?}");
    println!("{:?}", picked.next());
    println!("{picked:?}");
    drop(picked);
    println!("{map:?}");
    let rest: Vec<(u8, u8)> = map.extract_if(.., |_, _| true).collect();
    println!("{rest:?} {map:?}");
    let mut set: BTreeSet<u8> = (1..=10).collect();
    let taken: Vec<u8> = set.extract_if(4..=6, |_| true).collect();
    println!("{taken:?} {set:?}");
    let mut picked = set.extract_if(8.., |value| *value == 9);
    println!("{picked:?}");
    println!("{:?} {picked:?}", picked.next());
    drop(picked);
    println!("{set:?}");
    let mut keyed: BTreeMap<Key, Loud> = BTreeMap::from([
        (Key(1), Loud("k1")),
        (Key(2), Loud("k2")),
        (Key(3), Loud("k3")),
    ]);
    let taken: Vec<(Key, Loud)> = keyed.extract_if(..=Key(2), |_, _| true).collect();
    println!("{taken:?}");
    drop(taken);
    let taken: Vec<(Key, Loud)> = keyed.extract_if(..Key(9), |key, _| key.0 == 3).collect();
    println!("{taken:?} {}", keyed.len());
    let mut words: BTreeSet<String> = ["b", "a", "c"].into_iter().map(String::from).collect();
    let taken: Vec<String> = words
        .extract_if(String::from("b").., |word| word.as_str() == "c")
        .collect();
    println!("{taken:?} {words:?}");
}

fn tracked() {
    let mut list: LinkedList<u8> = LinkedList::from([1, 2]);
    let taken: Vec<u8> = list
        .extract_if(
            #[track_caller]
            |value| {
                println!("list {}", Location::caller());
                *value == 2
            },
        )
        .collect();
    let mut map = HashMap::from([(1_u8, 1_u8)]);
    let emptied: Vec<(u8, u8)> = map
        .extract_if(
            #[track_caller]
            |_, _| {
                println!("hash map {}", Location::caller());
                true
            },
        )
        .collect();
    let mut set = HashSet::from([1_u8]);
    let left = set
        .extract_if(
            #[track_caller]
            |_| {
                println!("hash set {}", Location::caller());
                false
            },
        )
        .count();
    let mut tree = BTreeMap::from([(1_u8, 1_u8)]);
    let removed = tree
        .extract_if(
            ..,
            #[track_caller]
            |_, _| {
                println!("tree map {}", Location::caller());
                true
            },
        )
        .count();
    let mut tree_set = BTreeSet::from([1_u8]);
    let kept = tree_set
        .extract_if(
            ..,
            #[track_caller]
            |_| {
                println!("tree set {}", Location::caller());
                false
            },
        )
        .count();
    println!("{taken:?} {emptied:?} {left} {removed} {kept}");
}

pub fn main() {
    lists();
    hashed();
    trees();
    tracked();
}

/// A closure that panics leaves the pair it was asked about, and ends the iteration: the tree's
/// edge is taken while it runs.
pub fn panic_case_tree_closure_panics() {
    let mut map: BTreeMap<u8, u8> = (1..=4).map(|key| (key, key)).collect();
    let outcome = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        map.extract_if(.., |key, _| {
            assert!(*key != 3, "asked about three");
            *key == 1
        })
        .count()
    }));
    println!("{} {map:?}", outcome.is_err());
    panic!("after {map:?}");
}

pub fn panic_case_list_closure_panics() {
    let mut list: LinkedList<u8> = (1..=4).collect();
    let outcome = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        list.extract_if(|value| {
            assert!(*value != 3, "asked about three");
            *value == 1
        })
        .count()
    }));
    println!("{} {list:?}", outcome.is_err());
    panic!("after {list:?}");
}
