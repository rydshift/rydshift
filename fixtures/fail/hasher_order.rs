// A hash map or set iterates in the order of its hasher. The runtime's is the order of
// insertion, which is a possible order of the random hasher's and of no other.

use std::collections::{HashMap, HashSet};
use std::hash::{BuildHasherDefault, DefaultHasher};

pub fn sizes() -> usize {
    let map: HashMap<u32, u32, BuildHasherDefault<DefaultHasher>> = HashMap::default();
    //~^ ERROR rydshift: a `HashMap` or `HashSet` with a hasher of its own iterates in an order the runtime does not reproduce
    let set: HashSet<u32, BuildHasherDefault<DefaultHasher>> = HashSet::default();
    //~^ ERROR rydshift: a `HashMap` or `HashSet` with a hasher of its own iterates in an order the runtime does not reproduce
    map.len() + set.len()
    //~^ ERROR rydshift: a `HashMap` or `HashSet` with a hasher of its own iterates in an order the runtime does not reproduce
    //~^^ ERROR rydshift: a `HashMap` or `HashSet` with a hasher of its own iterates in an order the runtime does not reproduce
}

pub fn random() -> usize {
    let map: HashMap<u32, u32> = HashMap::new();
    map.len()
}
