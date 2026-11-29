// Function pointers as the keys of a hash set and a tree set, which Rust hashes and orders by
// their addresses.

use std::collections::{BTreeSet, HashSet};

fn first() -> i32 {
    1
}

pub fn main() {
    let mut hashed: HashSet<fn() -> i32> = HashSet::new();
    hashed.insert(first);
    //~^ ERROR rydshift: a function pointer hashed or ordered
    let mut ordered: BTreeSet<fn() -> i32> = BTreeSet::new();
    ordered.insert(first);
    //~^ ERROR rydshift: a function pointer hashed or ordered
    println!("{} {}", hashed.len(), ordered.len());
}
