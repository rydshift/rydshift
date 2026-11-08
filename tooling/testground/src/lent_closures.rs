//! Covers: fixtures::closure_panic_drops.
//! A closure the standard library lends values to, which panics: what each collection keeps,
//! drops and gives back is what Rust's does. Keys with destructors a method makes from its
//! items and drops, and sets collected from equal values told apart by their destructors.

use std::cmp::Ordering;
use std::collections::{BTreeMap, BTreeSet, BinaryHeap, HashMap, HashSet, VecDeque};
use std::hash::{BuildHasherDefault, DefaultHasher, Hash, Hasher};
use std::hint::black_box;

use crate::kit::{Tick, owning, ticks};

/// A key with a destructor, ordered by its value.
#[derive(PartialEq, Eq, PartialOrd, Ord)]
struct Key(u8);

impl Drop for Key {
    fn drop(&mut self) {
        println!("drop key {}", self.0);
    }
}

/// Equal by its first field and dropped with its second: equal values are told apart.
struct Tagged(u8, u8);

impl PartialEq for Tagged {
    fn eq(&self, other: &Tagged) -> bool {
        self.0 == other.0
    }
}

impl Eq for Tagged {}

impl PartialOrd for Tagged {
    fn partial_cmp(&self, other: &Tagged) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Tagged {
    fn cmp(&self, other: &Tagged) -> Ordering {
        self.0.cmp(&other.0)
    }
}

impl Hash for Tagged {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.0.hash(state);
    }
}

impl Drop for Tagged {
    fn drop(&mut self) {
        println!("drop tagged {} {}", self.0, self.1);
    }
}

fn tagged(pairs: &[(u8, u8)]) -> impl Iterator<Item = Tagged> + '_ {
    pairs.iter().map(|&(value, tag)| Tagged(value, tag))
}

pub fn main() {
    let largest = ticks(10..14).into_iter().max_by_key(|tick| Key(tick.0 % 3));
    println!("largest {:?}", largest.as_ref().map(|tick| tick.0));
    drop(largest);
    let smallest = ticks(20..24).into_iter().min_by_key(|tick| Key(tick.0 % 3));
    println!("smallest {:?}", smallest.as_ref().map(|tick| tick.0));
    drop(smallest);
    let mut values = ticks(30..34);
    values.dedup_by_key(|tick| Key(tick.0 / 2));
    println!("deduplicated {}", values.len());
    drop(values);
    let ordered: BTreeSet<Tagged> = tagged(&[(1, 50), (2, 51), (1, 52)]).collect();
    println!("ordered {}", ordered.len());
    drop(ordered);
    let hashed: HashSet<Tagged> = tagged(&[(1, 60), (1, 61)]).collect();
    println!("hashed {}", hashed.len());
    drop(hashed);
    println!("end");
}

pub fn panic_case_vec_retain() {
    let mut values = ticks(0..5);
    values.retain(owning!("retain closure", |tick| {
        if black_box(tick.0) == 3 {
            panic!("retained {}", tick.0);
        }
        tick.0 % 2 == 0
    }));
}

pub fn panic_case_vec_retain_mut() {
    let mut values = ticks(10..15);
    values.retain_mut(owning!("retain mut closure", |tick| {
        if black_box(tick.0) == 13 {
            panic!("retained {}", tick.0);
        }
        tick.0 % 2 == 0
    }));
}

pub fn panic_case_vec_dedup_by() {
    let mut values = Vec::from([Tick(20), Tick(20), Tick(21), Tick(21), Tick(22)]);
    values.dedup_by(owning!("dedup closure", |later, earlier| {
        if black_box(later.0) == 21 && earlier.0 == 21 {
            panic!("compared {} {}", later.0, earlier.0);
        }
        later.0 == earlier.0
    }));
}

pub fn panic_case_vec_dedup_by_key() {
    let mut values = ticks(23..28);
    values.dedup_by_key(owning!("dedup key closure", |tick| {
        if black_box(tick.0) == 26 {
            panic!("keyed {}", tick.0);
        }
        Key(tick.0 / 2)
    }));
}

pub fn panic_case_vec_resize_with() {
    let mut values = Vec::new();
    let mut made = 0_u8;
    values.resize_with(
        2,
        owning!("resize closure", || {
            made = made.saturating_add(1);
            if made == 2 {
                panic!("resize maker");
            }
            Tick(105)
        }),
    );
}

pub fn panic_case_deque_retain() {
    let mut values: VecDeque<Tick> = ticks(30..35).into_iter().collect();
    values.retain(owning!("deque closure", |tick| {
        if black_box(tick.0) == 33 {
            panic!("retained {}", tick.0);
        }
        tick.0 % 2 == 0
    }));
}

pub fn panic_case_btree_map_retain() {
    let mut values: BTreeMap<u8, Tick> = (40..45).map(|key| (key, Tick(key))).collect();
    values.retain(owning!("tree closure", |key, _value| {
        if black_box(*key) == 43 {
            panic!("retained {key}");
        }
        key % 2 == 0
    }));
}

pub fn panic_case_hash_map_retain() {
    let mut values = HashMap::from([(50u8, Tick(50))]);
    values.retain(owning!("hash closure", |key, _value| black_box(*key) != 50
        || panic!("retained {key}")));
}

pub fn panic_case_btree_set_retain() {
    let mut values: BTreeSet<Tagged> = (60..65).map(|value| Tagged(value, value)).collect();
    values.retain(owning!("set closure", |tagged| {
        if black_box(tagged.0) == 63 {
            panic!("retained {}", tagged.0);
        }
        tagged.0 % 2 == 0
    }));
}

pub fn panic_case_hash_set_retain() {
    // A fixed hasher, so the order the set drops what it holds is the same on every run.
    let mut values: HashSet<Tagged, BuildHasherDefault<DefaultHasher>> =
        (65..70).map(|value| Tagged(value, value)).collect();
    values.retain(owning!("hash set closure", |tagged| black_box(tagged.0)
        != 67
        || panic!("retained {}", tagged.0)));
}

pub fn panic_case_heap_retain() {
    let mut values: BinaryHeap<Tagged> = (70..75).map(|value| Tagged(value, value)).collect();
    values.retain(owning!("heap closure", |tagged| black_box(tagged.0) != 72
        || panic!("retained {}", tagged.0)));
}

pub fn panic_case_hash_entry() {
    let mut values = HashMap::<u8, Tick>::new();
    let _ = values
        .entry(1)
        .or_insert_with(owning!("hash entry closure", || panic!("hash entry maker")));
}

pub fn panic_case_btree_entry() {
    let mut values = BTreeMap::<u8, Tick>::new();
    let _ = values
        .entry(1)
        .or_insert_with_key(owning!("tree entry closure", |key| panic!(
            "tree entry maker {key}"
        )));
}

pub fn panic_case_min_by() {
    let smallest = ticks(70..74).into_iter().min_by(|left, right| {
        if black_box(right.0) == 72 {
            panic!("compared {} {}", left.0, right.0);
        }
        left.0.cmp(&right.0)
    });
    println!("unreachable {}", smallest.is_some());
}

pub fn panic_case_min_by_key() {
    let smallest = ticks(80..84).into_iter().min_by_key(|tick| {
        if black_box(tick.0) == 82 {
            panic!("keyed {}", tick.0);
        }
        Key(tick.0)
    });
    println!("unreachable {}", smallest.is_some());
}
