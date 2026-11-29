//! Reserving room in a collection of values with a destructor moves them and drops none: a hash
//! table's `reserve`, and a deque's and a heap's `reserve` and `reserve_exact`. A keyed collection made from an
//! array drops the duplicates a later entry replaces.

use std::collections::{BTreeMap, BTreeSet, BinaryHeap, HashMap, HashSet, VecDeque};

#[derive(Debug)]
struct Noisy(&'static str);

impl Drop for Noisy {
    fn drop(&mut self) {
        println!("drop {}", self.0);
    }
}

impl PartialEq for Noisy {
    fn eq(&self, other: &Self) -> bool {
        self.0 == other.0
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
        self.0.cmp(other.0)
    }
}

impl std::hash::Hash for Noisy {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.0.hash(state);
    }
}

fn room() {
    let mut map = HashMap::new();
    map.insert(1, Noisy("map value"));
    map.reserve(64);
    println!("map reserved, holds {}", map.len());
    drop(map);
    let mut set = HashSet::new();
    set.insert(Noisy("set element"));
    set.reserve(64);
    println!("set reserved, holds {}", set.len());
    drop(set);
    let mut deque = VecDeque::from([Noisy("deque front"), Noisy("deque back")]);
    deque.rotate_left(1);
    deque.reserve(64);
    deque.reserve_exact(256);
    println!(
        "deque reserved, front {}",
        deque.front().map_or("none", |value| value.0)
    );
    drop(deque);
    let mut heap = BinaryHeap::from([Noisy("heap low"), Noisy("heap high")]);
    heap.reserve(64);
    heap.reserve_exact(256);
    println!(
        "heap reserved, top {}",
        heap.peek().map_or("none", |value| value.0)
    );
    drop(heap);
}

fn duplicates() {
    let tree = BTreeMap::from([(1, Noisy("tree first")), (1, Noisy("tree replacement"))]);
    println!("tree holds {}", tree.len());
    drop(tree);
    let set = BTreeSet::from([Noisy("tree set twice"), Noisy("tree set twice")]);
    println!("tree set holds {}", set.len());
    drop(set);
    let map = HashMap::from([(1, Noisy("map first")), (1, Noisy("map replacement"))]);
    println!("map holds {}", map.len());
    drop(map);
    let set = HashSet::from([Noisy("hash set twice"), Noisy("hash set twice")]);
    println!("hash set holds {}", set.len());
    drop(set);
    let heap = BinaryHeap::from([Noisy("from heap a"), Noisy("from heap b")]);
    println!("heap holds {}", heap.len());
    drop(heap);
}

pub fn main() {
    room();
    duplicates();
}
