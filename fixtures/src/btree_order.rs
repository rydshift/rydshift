//! A `BTreeMap` and a `BTreeSet` compare their keys as Rust's B-tree does, comparison for
//! comparison, so a key that prints what it compares prints the same; and they drop what Rust's
//! drop: the key an occupied entry is given, the key a removal takes out, the value an occupied
//! `or_insert` does not keep, and the key and value of an insert whose comparison panics.

use std::cmp::Ordering;
use std::collections::{BTreeMap, BTreeSet};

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

/// Makes the comparison `after` more from now on panic.
fn panic_after(after: u32) {
    unsafe {
        PANIC_AT = COMPARISONS + after;
    }
}

/// A key that counts its comparisons, says some of them, and says when it is dropped.
#[derive(Debug)]
struct Key {
    key: u32,
    id: u32,
}

impl Key {
    fn new(key: u32, id: u32) -> Key {
        Key { key, id }
    }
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

/// A value that says when it is dropped.
#[derive(Debug)]
struct Value(u32);

impl Drop for Value {
    fn drop(&mut self) {
        if self.0 >= 1000 {
            println!("drop value {}", self.0);
        }
    }
}

/// How many comparisons `run` made.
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
    let mut map = BTreeMap::new();
    for (id, key) in scrambled(count).into_iter().enumerate() {
        let id = u32::try_from(id).unwrap_or(u32::MAX);
        map.insert(Key::new(key, id), Value(id));
    }
    map
}

pub fn main() {
    let mut map = BTreeMap::new();
    counted("inserts", || map = filled(300));
    counted("gets", || {
        let found = (0..50)
            .filter(|key| map.contains_key(&Key::new(key * 20, 0)))
            .count();
        println!("found {found}");
    });
    counted("removals", || {
        for key in scrambled(120) {
            map.remove(&Key::new(key, 0));
        }
        println!("left {}", map.len());
    });
    counted("range", || {
        let keys: Vec<u32> = map
            .range(Key::new(100, 0)..Key::new(400, 0))
            .map(|(key, _)| key.key)
            .collect();
        println!("{} keys in range, first {:?}", keys.len(), keys.first());
    });
    counted("split", || {
        let upper = map.split_off(&Key::new(500, 0));
        println!("split {} and {}", map.len(), upper.len());
        map.append(&mut filled(40));
        println!("appended to {}", map.len());
    });
    counted("retain", || {
        map.retain(|key, _| key.key % 3 != 0);
        println!("kept {}", map.len());
    });
    counted("collected", || {
        let built: BTreeMap<Key, Value> = scrambled(90)
            .into_iter()
            .map(|key| (Key::new(key % 40, key), Value(key)))
            .collect();
        println!("collected {}", built.len());
    });

    // The key an occupied entry is given, the value `or_insert` does not keep, the key a removal
    // takes out, and the key an insert of an equal one brings.
    let mut small = BTreeMap::new();
    small.insert(Key::new(1, 1001), Value(1001));
    small.insert(Key::new(2, 1002), Value(1002));
    println!(
        "entry {}",
        small.entry(Key::new(1, 1003)).or_insert(Value(1004)).0
    );
    println!(
        "insert {:?}",
        small
            .insert(Key::new(2, 1005), Value(1006))
            .map(|old| old.0)
    );
    println!(
        "removed {:?}",
        small.remove(&Key::new(1, 0)).map(|value| value.0)
    );
    println!(
        "inserted {:?}",
        small
            .insert(Key::new(3, 1007), Value(1008))
            .map(|old| old.0)
    );

    let mut set: BTreeSet<Key> = scrambled(200)
        .into_iter()
        .map(|key| Key::new(key, key))
        .collect();
    let other: BTreeSet<Key> = scrambled(60)
        .into_iter()
        .map(|key| Key::new(key + 5, key))
        .collect();
    counted("set operations", || {
        println!("union {}", set.union(&other).count());
        println!("intersection {}", set.intersection(&other).count());
        println!("difference {}", set.difference(&other).count());
        println!("symmetric {}", set.symmetric_difference(&other).count());
        println!(
            "subset {} disjoint {}",
            other.is_subset(&set),
            set.is_disjoint(&other)
        );
    });
    counted("set changes", || {
        set.insert(Key::new(7, 7));
        set.remove(&Key::new(0, 0));
        println!(
            "set {} first {:?}",
            set.len(),
            set.first().map(|key| key.key)
        );
    });
}

/// An insert whose comparison panics drops the key it was given, then the value.
pub fn panic_case_insert_comparison_panics() {
    let mut map = filled(40);
    map.insert(Key::new(5000, 1999), Value(1999));
    panic_after(3);
    map.insert(Key::new(7, 1500), Value(1500));
}

/// An append whose comparison panics drops the pairs it had not merged.
pub fn panic_case_append_comparison_panics() {
    let mut map = filled(30);
    let mut other = BTreeMap::new();
    for key in [3, 900, 950, 999] {
        other.insert(Key::new(key, 1000 + key), Value(1000 + key));
    }
    panic_after(4);
    map.append(&mut other);
}

/// A range whose start is past its end panics.
pub fn panic_case_range_backwards() {
    let map = filled(10);
    let _ = map.range(Key::new(9, 0)..Key::new(2, 0)).count();
}
