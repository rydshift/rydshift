//! A closure the standard library lends values to, which panics: what a collection keeps,
//! drops and gives back is what Rust's does. And keys with destructors, which a method makes
//! from its items and drops, and sets collected from values with destructors.

use std::cmp::Ordering;
use std::collections::{BTreeMap, BTreeSet, BinaryHeap, HashMap, HashSet, VecDeque};
use std::hash::{BuildHasherDefault, DefaultHasher, Hash, Hasher};
use std::hint::black_box;

struct Noisy(u8);

impl Drop for Noisy {
    fn drop(&mut self) {
        println!("drop {}", self.0);
    }
}

fn noisy(range: std::ops::Range<u8>) -> Vec<Noisy> {
    range.map(Noisy).collect()
}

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

fn keys() {
    let largest = noisy(10..14)
        .into_iter()
        .max_by_key(|noisy| Key(noisy.0 % 3));
    println!("largest {:?}", largest.as_ref().map(|noisy| noisy.0));
    drop(largest);
    let smallest = noisy(20..24)
        .into_iter()
        .min_by_key(|noisy| Key(noisy.0 % 3));
    println!("smallest {:?}", smallest.as_ref().map(|noisy| noisy.0));
    drop(smallest);
    let mut values = noisy(30..34);
    values.dedup_by_key(|noisy| Key(noisy.0 / 2));
    println!("deduplicated {}", values.len());
    drop(values);
}

fn sets() {
    let ordered: BTreeSet<Tagged> = [(1, 50), (2, 51), (1, 52)]
        .into_iter()
        .map(|(value, tag)| Tagged(value, tag))
        .collect();
    println!("ordered {}", ordered.len());
    drop(ordered);
    let hashed: HashSet<Tagged> = [(1, 60), (1, 61)]
        .into_iter()
        .map(|(value, tag)| Tagged(value, tag))
        .collect();
    println!("hashed {}", hashed.len());
    drop(hashed);
}

pub fn main() {
    println!("keys");
    keys();
    println!("sets");
    sets();
    println!("end");
}

pub fn panic_case_vec_retain_panics() {
    let mut values = noisy(0..5);
    let capture = Noisy(100);
    values.retain(move |noisy| {
        let _ = &capture;
        if black_box(noisy.0) == 3 {
            panic!("retained {}", noisy.0);
        }
        noisy.0 % 2 == 0
    });
    println!("unreachable {}", values.len());
}

pub fn panic_case_vec_retain_mut_panics() {
    let mut values = noisy(10..15);
    let capture = Noisy(101);
    values.retain_mut(move |noisy| {
        let _ = &capture;
        if black_box(noisy.0) == 13 {
            panic!("retained {}", noisy.0);
        }
        noisy.0 % 2 == 0
    });
    println!("unreachable {}", values.len());
}

pub fn panic_case_vec_dedup_by_panics() {
    let mut values = Vec::from([Noisy(20), Noisy(20), Noisy(21), Noisy(21), Noisy(22)]);
    let capture = Noisy(102);
    values.dedup_by(move |later, earlier| {
        let _ = &capture;
        if black_box(later.0) == 21 && earlier.0 == 21 {
            panic!("compared {} {}", later.0, earlier.0);
        }
        later.0 == earlier.0
    });
    println!("unreachable {}", values.len());
}

pub fn panic_case_vec_dedup_by_key_panics() {
    let mut values = noisy(23..28);
    let capture = Noisy(103);
    values.dedup_by_key(move |noisy| {
        let _ = &capture;
        if black_box(noisy.0) == 26 {
            panic!("keyed {}", noisy.0);
        }
        Key(noisy.0 / 2)
    });
    println!("unreachable {}", values.len());
}

pub fn panic_case_vec_resize_with_panics() {
    let mut values = Vec::new();
    let capture = Noisy(104);
    let mut made = 0_u8;
    values.resize_with(2, move || {
        let _ = &capture;
        made = made.saturating_add(1);
        if made == 2 {
            panic!("resize maker");
        }
        Noisy(105)
    });
    println!("unreachable {}", values.len());
}

pub fn panic_case_deque_retain_panics() {
    let mut values: VecDeque<Noisy> = noisy(30..35).into_iter().collect();
    let capture = Noisy(106);
    values.retain(move |noisy| {
        let _ = &capture;
        if black_box(noisy.0) == 33 {
            panic!("retained {}", noisy.0);
        }
        noisy.0 % 2 == 0
    });
    println!("unreachable {}", values.len());
}

pub fn panic_case_btree_map_retain_panics() {
    let mut values: BTreeMap<u8, Noisy> = (40..45).map(|key| (key, Noisy(key))).collect();
    let capture = Noisy(107);
    values.retain(move |key, _| {
        let _ = &capture;
        if black_box(*key) == 43 {
            panic!("retained {key}");
        }
        key % 2 == 0
    });
    println!("unreachable {}", values.len());
}

pub fn panic_case_hash_map_retain_panics() {
    let mut values = HashMap::from([(50u8, Noisy(50))]);
    let capture = Noisy(108);
    values.retain(move |key, _| {
        let _ = &capture;
        black_box(*key) != 50 || panic!("retained {key}")
    });
    println!("unreachable {}", values.len());
}

pub fn panic_case_btree_set_retain_panics() {
    let mut values: BTreeSet<Tagged> = (60..65).map(|value| Tagged(value, value)).collect();
    let capture = Noisy(109);
    values.retain(move |tagged| {
        let _ = &capture;
        if black_box(tagged.0) == 63 {
            panic!("retained {}", tagged.0);
        }
        tagged.0 % 2 == 0
    });
    println!("unreachable {}", values.len());
}

pub fn panic_case_hash_set_retain_panics() {
    // A fixed hasher, so the order the set drops what it holds is the same on every run.
    let mut values: HashSet<Tagged, BuildHasherDefault<DefaultHasher>> =
        (65..70).map(|value| Tagged(value, value)).collect();
    let capture = Noisy(110);
    values.retain(move |tagged| {
        let _ = &capture;
        if black_box(tagged.0) == 67 {
            panic!("retained {}", tagged.0);
        }
        true
    });
    println!("unreachable {}", values.len());
}

pub fn panic_case_heap_retain_panics() {
    let mut values: BinaryHeap<Tagged> = (70..75).map(|value| Tagged(value, value)).collect();
    let capture = Noisy(111);
    values.retain(move |tagged| {
        let _ = &capture;
        if black_box(tagged.0) == 72 {
            panic!("retained {}", tagged.0);
        }
        true
    });
    println!("unreachable {}", values.len());
}

pub fn panic_case_hash_entry_closure_panics() {
    let mut values = HashMap::<u8, Noisy>::new();
    let capture = Noisy(112);
    let _ = values.entry(1).or_insert_with(move || {
        let _ = &capture;
        panic!("hash entry maker")
    });
    println!("unreachable {}", values.len());
}

pub fn panic_case_btree_entry_closure_panics() {
    let mut values = BTreeMap::<u8, Noisy>::new();
    let capture = Noisy(113);
    let _ = values.entry(1).or_insert_with_key(move |key| {
        let _ = &capture;
        panic!("tree entry maker {key}")
    });
    println!("unreachable {}", values.len());
}

pub fn panic_case_min_by_panics() {
    let smallest = noisy(70..74).into_iter().min_by(|left, right| {
        if black_box(right.0) == 72 {
            panic!("compared {} {}", left.0, right.0);
        }
        left.0.cmp(&right.0)
    });
    println!("unreachable {}", smallest.is_some());
}

pub fn panic_case_min_by_key_panics() {
    let smallest = noisy(80..84).into_iter().min_by_key(|noisy| {
        if black_box(noisy.0) == 82 {
            panic!("keyed {}", noisy.0);
        }
        Key(noisy.0)
    });
    println!("unreachable {}", smallest.is_some());
}
