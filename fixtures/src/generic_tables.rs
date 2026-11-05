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

/// Tables of an iterator's items, through a blanket impl at every iterator that reaches itself at
/// the iterator's enumeration, as itertools' does: what each table grows by is composed of the
/// items' layout.
trait Tallied: Iterator + Sized {
    fn distinct(self) -> HashSet<Self::Item>
    where
        Self::Item: Hash + Eq,
    {
        self.collect()
    }

    fn tallied(self) -> HashMap<Self::Item, usize>
    where
        Self::Item: Hash + Eq,
    {
        let mut tallies = HashMap::new();
        for item in self {
            *tallies.entry(item).or_insert(0) += 1;
        }
        tallies
    }

    fn tallied_positions(self) -> Vec<((usize, Self::Item), usize)>
    where
        Self::Item: Hash + Eq + Ord,
    {
        let tallies = self.enumerate().tallied();
        println!("positions {}", tallies.capacity());
        let mut entries: Vec<((usize, Self::Item), usize)> = tallies.into_iter().collect();
        entries.sort();
        entries
    }
}

impl<T: Iterator> Tallied for T {}

/// The capacities of a set and a map of `T`, made by `Tallied`, once each holds one item.
fn tallied_one<T: Hash + Eq + Ord + Copy + Debug>(item: T) {
    println!(
        "{} {}",
        [item].into_iter().distinct().capacity(),
        [item].into_iter().tallied().capacity()
    );
    println!("{:?}", [item, item].into_iter().tallied_positions());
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
    tallied_one(());
    tallied_one(7u8);
    tallied_one(7u16);
    tallied_one([7u8; 3]);
    tallied_one(7u64);
}
