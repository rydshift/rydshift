//! Covers: fixtures::btree_order, fixtures::map_owned_views.
//! `BTreeMap` and `BTreeSet` compare keys as Rust's B-tree does, comparison for comparison, and
//! drop what Rust's drop: the key an occupied entry is given, a removal's key, the value an
//! occupied `or_insert` does not keep, and what an insert or append whose comparison panics
//! held; a map's keys or values taken by value, each item dropping the other half as it goes.

use std::cmp::Ordering;
use std::collections::{BTreeMap, BTreeSet, HashMap};

use crate::kit::{Brittle, Loud};

static mut COMPARISONS: u32 = 0;
static mut PANIC_AT: u32 = 0;

fn comparisons() -> u32 {
    unsafe { COMPARISONS }
}

fn set_comparisons(count: u32) {
    unsafe {
        COMPARISONS = count;
    }
}

fn panic_after(after: u32) {
    unsafe {
        PANIC_AT = COMPARISONS + after;
    }
}

/// A key that counts its comparisons and says when it is dropped.
#[derive(Debug)]
struct Key {
    key: u32,
    id: u32,
}

impl PartialEq for Key {
    fn eq(&self, other: &Self) -> bool {
        self.cmp(other) == Ordering::Equal
    }
}

impl Eq for Key {}

impl PartialOrd for Key {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Key {
    fn cmp(&self, other: &Self) -> Ordering {
        let count = comparisons() + 1;
        set_comparisons(count);
        if count == unsafe { PANIC_AT } {
            panic!("comparison {count} panics");
        }
        self.key.cmp(&other.key)
    }
}

impl Drop for Key {
    fn drop(&mut self) {
        if self.id >= 1000 {
            println!("drop key {} #{}", self.key, self.id);
        }
    }
}

#[derive(Debug)]
struct Value(u32);

impl Drop for Value {
    fn drop(&mut self) {
        if self.0 >= 1000 {
            println!("drop value {}", self.0);
        }
    }
}

fn key(key: u32, id: u32) -> Key {
    Key { key, id }
}

fn counted(label: &str, run: impl FnOnce()) {
    set_comparisons(0);
    run();
    println!("{label}: {} comparisons", comparisons());
}

fn scrambled(count: u32) -> Vec<u32> {
    (0..count)
        .map(|index| index.wrapping_mul(2_654_435_761) % 1000)
        .collect()
}

fn filled(count: u32) -> BTreeMap<Key, Value> {
    scrambled(count)
        .into_iter()
        .zip(0..)
        .map(|(value, id)| (key(value, id), Value(id)))
        .collect()
}

fn compared() {
    let mut map = BTreeMap::new();
    counted("inserts", || map = filled(300));
    counted("gets", || {
        println!(
            "found {}",
            (0..50)
                .filter(|value| map.contains_key(&key(value * 20, 0)))
                .count()
        )
    });
    counted("removals", || {
        for value in scrambled(120) {
            map.remove(&key(value, 0));
        }
    });
    counted("range", || {
        let keys: Vec<u32> = map
            .range(key(100, 0)..key(400, 0))
            .map(|(key, _)| key.key)
            .collect();
        println!("{} keys in range, first {:?}", keys.len(), keys.first());
    });
    counted("split", || {
        let upper = map.split_off(&key(500, 0));
        map.append(&mut filled(40));
        println!("split {} appended to {}", upper.len(), map.len());
    });
    counted("retain", || map.retain(|key, _| key.key % 3 != 0));
    counted("collected", || {
        let built: BTreeMap<Key, Value> = scrambled(90)
            .into_iter()
            .map(|value| (key(value % 40, value), Value(value)))
            .collect();
        println!("collected {}", built.len());
    });
    let mut small = BTreeMap::new();
    small.insert(key(1, 1001), Value(1001));
    small.insert(key(2, 1002), Value(1002));
    println!(
        "entry {}",
        small.entry(key(1, 1003)).or_insert(Value(1004)).0
    );
    println!(
        "insert {:?}",
        small.insert(key(2, 1005), Value(1006)).map(|old| old.0)
    );
    println!(
        "removed {:?}",
        small.remove(&key(1, 0)).map(|value| value.0)
    );
    println!(
        "inserted {:?}",
        small.insert(key(3, 1007), Value(1008)).map(|old| old.0)
    );
    let mut set: BTreeSet<Key> = scrambled(200)
        .into_iter()
        .map(|value| key(value, value))
        .collect();
    let other: BTreeSet<Key> = scrambled(60)
        .into_iter()
        .map(|value| key(value + 5, value))
        .collect();
    counted("set operations", || {
        println!(
            "{} {} {}",
            set.union(&other).count(),
            set.intersection(&other).count(),
            set.difference(&other).count()
        );
        println!(
            "{} {} {}",
            set.symmetric_difference(&other).count(),
            other.is_subset(&set),
            set.is_disjoint(&other)
        );
    });
    counted("set changes", || {
        set.insert(key(7, 7));
        set.remove(&key(0, 0));
        println!(
            "set {} first {:?}",
            set.len(),
            set.first().map(|key| key.key)
        );
    });
}

fn tree() -> BTreeMap<Loud, Loud> {
    BTreeMap::from([
        (Loud("key a"), Loud("value a")),
        (Loud("key b"), Loud("value b")),
        (Loud("key c"), Loud("value c")),
    ])
}

fn first_of<Items: Iterator>(mut items: Items) -> Option<Items::Item> {
    items.next()
}

fn views() {
    let mut pairs = tree().into_iter();
    println!("first pair {:?}", pairs.next());
    drop(pairs);
    let hashed = HashMap::from([(Loud("hash pair key"), Loud("hash pair value"))]).into_iter();
    println!("hint {:?}", hashed.size_hint());
    drop(hashed);
    let mut keys = tree().into_keys();
    println!("first key {:?} hint {:?}", keys.next(), keys.size_hint());
    drop(keys);
    let mut values = tree().into_values();
    println!("last value {:?} len {}", values.next_back(), values.len());
    drop(values);
    println!(
        "generic {:?} {}",
        first_of(tree().into_keys()),
        tree().into_values().count()
    );
    let collected: Vec<Loud> = tree().into_values().collect();
    println!("collected {collected:?}");
    drop(collected);
    let keys: Vec<Loud> = HashMap::from([(Loud("hash key"), Loud("hash value"))])
        .into_keys()
        .collect();
    println!("hash keys {keys:?}");
    drop(keys);
    println!(
        "hash values {}",
        HashMap::from([(Loud("hash key 2"), Loud("hash value 2"))])
            .into_values()
            .count()
    );
    let lengths: Vec<usize> =
        BTreeMap::from([(1, String::from("one")), (2, String::from("three"))])
            .into_values()
            .map(|text| text.len())
            .collect();
    let sum: u32 = BTreeMap::from([(3_u32, 'c'), (1, 'a')]).into_keys().sum();
    println!("lengths {lengths:?} sum {sum}");
}

pub fn main() {
    compared();
    views();
}

pub fn panic_case_insert_comparison() {
    let mut map = filled(40);
    map.insert(key(5000, 1999), Value(1999));
    panic_after(3);
    map.insert(key(7, 1500), Value(1500));
}

pub fn panic_case_append_comparison() {
    let mut map = filled(30);
    let mut other: BTreeMap<Key, Value> = [3, 900, 950, 999]
        .into_iter()
        .map(|value| (key(value, 1000 + value), Value(1000 + value)))
        .collect();
    panic_after(4);
    map.append(&mut other);
}

pub fn panic_case_range_backwards() {
    let map = filled(10);
    let _ = map.range(key(9, 0)..key(2, 0)).count();
}

/// The value beside the key being taken panics as it drops: the key goes as the panic unwinds,
/// then the pairs the iterator still holds.
pub fn panic_case_other_half() {
    let map = BTreeMap::from([
        (Loud("kept key"), Brittle::panicking("explodes")),
        (Loud("left key"), Brittle::quiet("left value")),
    ]);
    let mut keys = map.into_keys();
    println!("never reached {:?}", keys.next());
}
