//! Covers: fixtures::hash_growth.
//! How a hash table grows: a key hashes once per operation and every key again as the table
//! grows, under any hasher; what an insert, an entry, a removal and set operations drop; and an
//! insert whose hash panics, and a growth one of whose hashes does.

use crate::hash_tables::{Counted, Value, counted, hashed, measured, panic_after, reset, tagged};
use std::collections::{HashMap, HashSet};
use std::hash::{Hash, Hasher};

/// A key of one byte, whose table starts with sixteen buckets.
#[derive(Debug, Eq, PartialEq)]
struct Tiny(u8);

impl Hash for Tiny {
    fn hash<H: Hasher>(&self, state: &mut H) {
        hashed();
        self.0.hash(state);
    }
}
/// Hash counts are the same under any hasher; only counts and sorted contents are printed of
/// `RandomState`'s maps.
fn growth() {
    reset();
    let mut map: HashMap<Counted, Value> = HashMap::new();
    measured("inserts", || {
        (0..100).for_each(|key| drop(map.insert(tagged(key, 0), Value(0))))
    });
    measured("repeats", || {
        (0..20).for_each(|key| drop(map.insert(tagged(key, 0), Value(0))))
    });
    measured("gets", || {
        println!(
            "found {}",
            (0..150)
                .filter(|key| map.contains_key(&counted(*key)))
                .count()
        )
    });
    measured("entries", || {
        for key in 200..260 {
            map.entry(counted(key)).or_insert(Value(0));
        }
    });
    measured("removals", || {
        (0..40).for_each(|key| drop(map.remove(&counted(key))))
    });
    measured("small refill", || {
        let mut refilled: HashMap<Counted, Value> = HashMap::new();
        (0..12).for_each(|key| drop(refilled.insert(counted(key), Value(0))));
        (0..8).for_each(|key| drop(refilled.remove(&counted(key))));
        (20..40).for_each(|key| drop(refilled.insert(counted(key), Value(0))));
        println!("refilled {}", refilled.len());
    });
    measured("drain and grow", || {
        let mut copy: HashMap<Counted, Value> = HashMap::new();
        copy.extend(map.drain().take(30));
        (300..340).for_each(|key| drop(copy.insert(counted(key), Value(0))));
        println!("copy {} map {}", copy.len(), map.len());
    });
    measured("with capacity", || {
        let mut sized: HashMap<Counted, Value> = HashMap::with_capacity(50);
        (0..60).for_each(|key| drop(sized.insert(counted(key), Value(0))));
    });
    measured("collected", || {
        let built: HashMap<Counted, Value> =
            (0..70).map(|key| (counted(key % 50), Value(0))).collect();
        println!("collected {}", built.len());
    });
    measured("small entries", || {
        let tiny: HashSet<Tiny> = (0..40).map(Tiny).collect();
        println!("tiny {}", tiny.len());
    });
    measured("sets", || {
        let left: HashSet<Tiny> = (20..30).map(Tiny).collect();
        let right: HashSet<Tiny> = (0..60).map(Tiny).collect();
        let apart: HashSet<Tiny> = (100..110).map(Tiny).collect();
        println!(
            "{} {} {} {}",
            left.union(&right).count(),
            left.intersection(&right).count(),
            left.is_subset(&right),
            left.is_disjoint(&apart)
        );
    });
    let mut small: HashMap<Counted, Value> = HashMap::new();
    small.insert(tagged(1, 1001), Value(1001));
    small.insert(tagged(2, 1002), Value(1002));
    println!(
        "entry {}",
        small.entry(tagged(1, 1003)).or_insert(Value(1004)).0
    );
    println!(
        "insert {:?}",
        small.insert(tagged(2, 1005), Value(1006)).map(|old| old.0)
    );
    println!(
        "removed {:?}",
        small.remove(&counted(1)).map(|value| value.0)
    );
    let mut keys: Vec<u64> = small.keys().map(|key| key.at).collect();
    keys.sort_unstable();
    println!("{keys:?}");
}

pub fn main() {
    growth();
}

/// An insert whose hash panics drops the value it was given, then the key.
pub fn panic_case_insert_hash() {
    reset();
    let mut map: HashMap<Counted, Value> = HashMap::new();
    map.insert(tagged(1, 1001), Value(1001));
    panic_after(1);
    map.insert(tagged(7, 1500), Value(1500));
}

/// A table that grows hashes every key again, and one of those hashes panics.
pub fn panic_case_growth_hash() {
    reset();
    let mut map: HashMap<Counted, Value> = HashMap::new();
    for key in 0..3 {
        map.insert(counted(key), Value(0));
    }
    panic_after(2);
    map.insert(tagged(9, 1009), Value(1009));
}
