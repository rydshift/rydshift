//! A keyed collection drops what a second entry for a key brings or replaces: `insert` the key
//! it is handed and gives back the value it replaces, a set's `insert` the element, `entry` the
//! key of an occupied entry, `insert_entry` the value the entry held, `extend` and `append` each
//! duplicate, and `into_keys` and `into_values` the other half of each entry.

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};

#[derive(Debug)]
struct Noisy {
    name: &'static str,
    key: u8,
    panic: bool,
}

fn noisy(name: &'static str, key: u8) -> Noisy {
    Noisy {
        name,
        key,
        panic: false,
    }
}

impl Drop for Noisy {
    fn drop(&mut self) {
        println!("drop {}", self.name);
        if self.panic {
            panic!("drop {} panics", self.name);
        }
    }
}

impl PartialEq for Noisy {
    fn eq(&self, other: &Self) -> bool {
        self.key == other.key
    }
}

impl Eq for Noisy {}

impl PartialOrd for Noisy {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Noisy {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.key.cmp(&other.key)
    }
}

impl std::hash::Hash for Noisy {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.key.hash(state);
    }
}

fn trees() {
    let mut tree = BTreeMap::new();
    tree.insert(noisy("tree key", 1), noisy("tree value", 1));
    let replaced = tree.insert(noisy("tree second key", 1), noisy("tree second value", 1));
    println!(
        "tree insert gave back {}",
        replaced.as_ref().map_or("none", |value| value.name)
    );
    drop(replaced);
    let entry = tree.entry(noisy("tree entry key", 1));
    println!("tree entry made");
    drop(entry);
    let removed = tree.remove(&noisy("tree probe", 1));
    println!(
        "tree remove gave {}",
        removed.as_ref().map_or("none", |value| value.name)
    );
    drop(removed);
    let mut set = BTreeSet::new();
    set.insert(noisy("tree set first", 2));
    let added = set.insert(noisy("tree set second", 2));
    println!("tree set insert added {added}");
    set.extend([noisy("tree set extended", 2), noisy("tree set new", 3)]);
    println!("tree set holds {}", set.len());
    let mut other = BTreeSet::from([
        noisy("tree set appended", 3),
        noisy("tree set appended new", 4),
    ]);
    set.append(&mut other);
    println!("tree set holds {}", set.len());
    drop(set);
    let tree = BTreeMap::from([
        (noisy("keys key a", 1), noisy("keys value a", 1)),
        (noisy("keys key b", 2), noisy("keys value b", 2)),
    ]);
    let keys: Vec<Noisy> = tree.into_keys().collect();
    println!("into_keys gave {}", keys.len());
    drop(keys);
    let tree = BTreeMap::from([(noisy("values key a", 1), noisy("values value a", 1))]);
    let values: Vec<Noisy> = tree.into_values().collect();
    println!("into_values gave {}", values.len());
    drop(values);
}

fn hashed() {
    let mut map = HashMap::new();
    map.insert(noisy("map key", 1), noisy("map value", 1));
    let replaced = map.insert(noisy("map second key", 1), noisy("map second value", 1));
    println!(
        "map insert gave back {}",
        replaced.as_ref().map_or("none", |value| value.name)
    );
    drop(replaced);
    let entry = map.entry(noisy("map entry key", 1));
    println!("map entry made");
    drop(entry);
    let entry = map
        .entry(noisy("insert_entry key", 1))
        .insert_entry(noisy("insert_entry value", 1));
    println!("insert_entry holds {}", entry.get().name);
    let removed = map.remove(&noisy("map probe", 1));
    println!(
        "map remove gave {}",
        removed.as_ref().map_or("none", |value| value.name)
    );
    drop(removed);
    let mut set = HashSet::new();
    set.insert(noisy("hash set first", 2));
    let added = set.insert(noisy("hash set second", 2));
    println!("hash set insert added {added}");
    set.extend([noisy("hash set extended", 2)]);
    println!("hash set holds {}", set.len());
    drop(set);
}

pub fn main() {
    trees();
    hashed();
}

pub fn panic_case_tree_insert_key_drop_panics() {
    let mut tree = BTreeMap::new();
    tree.insert(noisy("tree held key", 1), noisy("tree held value", 1));
    let second = Noisy {
        name: "tree second key panics",
        key: 1,
        panic: true,
    };
    let _replaced = tree.insert(second, noisy("tree replacing value", 1));
}

pub fn panic_case_set_insert_duplicate_drop_panics() {
    let mut set = BTreeSet::new();
    set.insert(noisy("tree set held", 2));
    set.insert(Noisy {
        name: "tree set duplicate panics",
        key: 2,
        panic: true,
    });
}

pub fn panic_case_map_insert_key_drop_panics() {
    let mut map = HashMap::new();
    map.insert(noisy("map held key", 1), noisy("map held value", 1));
    let second = Noisy {
        name: "map second key panics",
        key: 1,
        panic: true,
    };
    let _replaced = map.insert(second, noisy("map replacing value", 1));
}
