//! A `HashMap` hashes a key once for each operation, and every key again when its table grows,
//! as Rust's does: a key that counts its hashes counts the same. A table of small entries
//! starts with more buckets, so it grows later. And a map drops what Rust's drops: the key an
//! occupied entry is given, the key a removal takes out, the value an occupied `or_insert` does
//! not keep, and the key and value of an insert whose hash panics. Only counts and sorted
//! contents are printed: the order of a map is its hasher's.

use std::collections::{HashMap, HashSet};
use std::hash::{Hash, Hasher};

static mut HASHES: u32 = 0;
static mut PANIC_AT: u32 = 0;

fn hashes() -> u32 {
    unsafe { HASHES }
}

fn hashed() {
    unsafe {
        HASHES += 1;
        let count = HASHES;
        if count == PANIC_AT {
            panic!("hash {count} panics");
        }
    }
}

fn reset() {
    unsafe {
        HASHES = 0;
        PANIC_AT = 0;
    }
}

fn panic_after(after: u32) {
    unsafe {
        PANIC_AT = HASHES + after;
    }
}

/// A key that counts its hashes and says when it is dropped.
#[derive(Debug)]
struct Key {
    key: u32,
    id: u32,
}

impl PartialEq for Key {
    fn eq(&self, other: &Self) -> bool {
        self.key == other.key
    }
}

impl Eq for Key {}

impl Hash for Key {
    fn hash<H: Hasher>(&self, state: &mut H) {
        hashed();
        self.key.hash(state);
    }
}

impl Drop for Key {
    fn drop(&mut self) {
        if self.id >= 1000 {
            println!("drop key {} #{}", self.key, self.id);
        }
    }
}

/// A key of one byte, whose table starts with sixteen buckets.
#[derive(Debug, PartialEq, Eq)]
struct Tiny(u8);

impl Hash for Tiny {
    fn hash<H: Hasher>(&self, state: &mut H) {
        hashed();
        self.0.hash(state);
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

fn counted(label: &str, run: impl FnOnce()) {
    let before = hashes();
    run();
    println!("{label}: {} hashes", hashes() - before);
}

fn sorted(map: &HashMap<Key, Value>) -> Vec<u32> {
    let mut keys: Vec<u32> = map.keys().map(|key| key.key).collect();
    keys.sort_unstable();
    keys
}

pub fn main() {
    reset();
    let mut map: HashMap<Key, Value> = HashMap::new();
    counted("inserts", || {
        for key in 0..100 {
            map.insert(Key { key, id: key }, Value(key));
        }
    });
    counted("repeats", || {
        for key in 0..20 {
            map.insert(Key { key, id: key }, Value(key));
        }
    });
    counted("gets", || {
        let found = (0..150)
            .filter(|key| map.contains_key(&Key { key: *key, id: 0 }))
            .count();
        println!("found {found}");
    });
    counted("entries", || {
        for key in 200..260 {
            map.entry(Key { key, id: key }).or_insert(Value(key));
        }
        println!("entries {}", map.len());
    });
    counted("removals", || {
        for key in 0..40 {
            map.remove(&Key { key, id: 0 });
        }
    });
    // A table of sixteen buckets or fewer frees the bucket of an entry it loses; a larger one may
    // keep it, as its hasher's random keys place the entry, so only a small one is grown after.
    counted("small refill", || {
        let mut refilled: HashMap<Key, Value> = HashMap::new();
        for key in 0..12 {
            refilled.insert(Key { key, id: key }, Value(key));
        }
        for key in 0..8 {
            refilled.remove(&Key { key, id: 0 });
        }
        for key in 20..40 {
            refilled.insert(Key { key, id: key }, Value(key));
        }
        println!("refilled {}", refilled.len());
    });
    counted("clone and grow", || {
        let mut copy: HashMap<Key, Value> = HashMap::new();
        copy.extend(map.drain().take(30));
        for key in 300..340 {
            copy.insert(Key { key, id: key }, Value(key));
        }
        println!("copy {} map {}", copy.len(), map.len());
    });
    counted("with capacity", || {
        let mut sized: HashMap<Key, Value> = HashMap::with_capacity(50);
        for key in 0..60 {
            sized.insert(Key { key, id: key }, Value(key));
        }
        println!("sized {}", sized.len());
    });
    counted("collected", || {
        let built: HashMap<Key, Value> = (0..70)
            .map(|key| {
                (
                    Key {
                        key: key % 50,
                        id: key,
                    },
                    Value(key),
                )
            })
            .collect();
        println!("collected {} {:?}", built.len(), sorted(&built).last());
    });
    counted("small entries", || {
        let mut tiny: HashSet<Tiny> = HashSet::new();
        for byte in 0..40 {
            tiny.insert(Tiny(byte));
        }
        println!("tiny {}", tiny.len());
    });
    counted("sets", || {
        // Each check reads every element: one that stops early stops where the hasher's order
        // puts the first element that decides it.
        let left: HashSet<Tiny> = (20..30).map(Tiny).collect();
        let right: HashSet<Tiny> = (0..60).map(Tiny).collect();
        let apart: HashSet<Tiny> = (100..110).map(Tiny).collect();
        println!(
            "union {} intersection {}",
            left.union(&right).count(),
            left.intersection(&right).count()
        );
        println!(
            "subset {} disjoint {}",
            left.is_subset(&right),
            left.is_disjoint(&apart)
        );
    });

    let mut small: HashMap<Key, Value> = HashMap::new();
    small.insert(Key { key: 1, id: 1001 }, Value(1001));
    small.insert(Key { key: 2, id: 1002 }, Value(1002));
    println!(
        "entry {}",
        small
            .entry(Key { key: 1, id: 1003 })
            .or_insert(Value(1004))
            .0
    );
    println!(
        "insert {:?}",
        small
            .insert(Key { key: 2, id: 1005 }, Value(1006))
            .map(|old| old.0)
    );
    println!(
        "removed {:?}",
        small.remove(&Key { key: 1, id: 0 }).map(|value| value.0)
    );
    println!("{:?}", sorted(&small));
}

/// An insert whose hash panics drops the value it was given, then the key.
pub fn panic_case_hash_panics() {
    reset();
    let mut map: HashMap<Key, Value> = HashMap::new();
    map.insert(Key { key: 1, id: 1001 }, Value(1001));
    panic_after(1);
    map.insert(Key { key: 7, id: 1500 }, Value(1500));
}

/// A table that grows hashes every key again, and one of those hashes panics: the map is left
/// as it was, and the insert drops what it was given.
pub fn panic_case_rehash_panics() {
    reset();
    let mut map: HashMap<Key, Value> = HashMap::new();
    for key in 0..3 {
        map.insert(Key { key, id: key }, Value(key));
    }
    panic_after(2);
    map.insert(Key { key: 9, id: 1009 }, Value(1009));
}
