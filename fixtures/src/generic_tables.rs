//! Hash maps and sets made in generic code, whose growth reads the size of their entries: how many
//! buckets a small table starts with follows from whether an entry is one byte, three, or more,
//! so the capacity each reports after each insert shows which the generic code was handed.

use std::collections::{HashMap, HashSet};
use std::fmt::Debug;
use std::hash::Hash;

/// The capacities of a map of `K` to `V` and a set of `K`, made generic, as each grows.
fn grown<K: Hash + Eq + Clone + Ord + Debug, V: Clone + Debug>(keys: &[K], value: V) {
    let mut map: HashMap<K, V> = HashMap::new();
    let mut set: HashSet<K> = HashSet::with_capacity(1);
    let mut pairs: HashMap<(K, u8), Option<V>> = HashMap::default();
    let mut capacities = Vec::new();
    for key in keys {
        map.insert(key.clone(), value.clone());
        set.insert(key.clone());
        pairs.insert((key.clone(), 1), Some(value.clone()));
        capacities.push((map.capacity(), set.capacity(), pairs.capacity()));
    }
    let mut entries: Vec<(&K, &V)> = map.iter().collect();
    entries.sort_by(|left, right| left.0.cmp(right.0));
    println!("{capacities:?}");
    println!("{entries:?} {}", pairs.len());
}

/// A map made through `Default` in generic code, as a field of a generic struct is.
struct Index<K: Hash + Eq> {
    seen: HashMap<K, ()>,
}

impl<K: Hash + Eq> Default for Index<K> {
    fn default() -> Self {
        Index {
            seen: HashMap::default(),
        }
    }
}

fn indexed<K: Hash + Eq + Clone>(keys: &[K]) -> Vec<usize> {
    let mut index: Index<K> = Index::default();
    keys.iter()
        .map(|key| {
            index.seen.insert(key.clone(), ());
            index.seen.capacity()
        })
        .collect()
}

pub fn main() {
    let bytes: Vec<u8> = (0..20).collect();
    let pairs: Vec<u16> = (0..20).collect();
    let wide: Vec<u64> = (0..20).collect();
    grown(&bytes, ());
    grown(&bytes, 7u8);
    grown(&pairs, ());
    grown(&pairs, [0u8; 2]);
    grown(&wide, ());
    grown(&wide, String::from("value"));
    println!("{:?}", indexed(&bytes));
    println!("{:?}", indexed(&pairs));
    println!("{:?}", indexed(&wide));
}
