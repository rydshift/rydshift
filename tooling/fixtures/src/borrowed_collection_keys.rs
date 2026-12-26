//! Maps and sets query stored keys through a program-defined `Borrow<str>` implementation.

use std::borrow::Borrow;
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::hash::{BuildHasherDefault, DefaultHasher};

#[derive(Debug, Hash, PartialEq, Eq, PartialOrd, Ord)]
struct Key(String);

impl Borrow<str> for Key {
    fn borrow(&self) -> &str {
        &self.0
    }
}

type Stable = BuildHasherDefault<DefaultHasher>;

pub fn main() {
    let mut hash_map: HashMap<Key, i32, Stable> = HashMap::default();
    hash_map.insert(Key("alpha".to_string()), 10);
    println!(
        "{:?} {}",
        hash_map.get("alpha"),
        hash_map.contains_key("beta")
    );
    if let Some(value) = hash_map.get_mut("alpha") {
        *value += 2;
    }
    println!(
        "{:?} {:?}",
        hash_map.get_key_value("alpha"),
        hash_map.get_key_value("none")
    );
    println!("{:?}", hash_map.remove_entry("alpha"));

    let mut hash_set: HashSet<Key, Stable> = HashSet::default();
    hash_set.insert(Key("beta".to_string()));
    println!("{:?} {}", hash_set.get("beta"), hash_set.contains("beta"));
    println!("{}", hash_set.remove("beta"));

    let mut tree_map = BTreeMap::new();
    tree_map.insert(Key("gamma".to_string()), 20);
    println!(
        "{:?} {}",
        tree_map.get("gamma"),
        tree_map.contains_key("delta")
    );
    if let Some(value) = tree_map.get_mut("gamma") {
        *value += 3;
    }
    println!(
        "{:?} {:?}",
        tree_map.get_key_value("gamma"),
        tree_map.get_key_value("none")
    );
    println!("{:?}", tree_map.remove_entry("gamma"));

    let mut tree_set = BTreeSet::new();
    tree_set.insert(Key("delta".to_string()));
    println!("{:?} {}", tree_set.get("delta"), tree_set.contains("delta"));
    println!("{}", tree_set.remove("delta"));
}
