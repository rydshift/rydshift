//@ backend: swift
//@ flags: --islands
// A Swift island's standard library is rustc's, whose maps keep their entries where their hashes
// put them and whose `RandomState` hands over none of its keys: a map rebuilt from its entries on
// the other side would be laid out otherwise, so neither crosses.

use std::collections::{HashMap, HashSet};
use std::hash::RandomState;

pub fn takes_a_map(counts: HashMap<String, u32>) -> u32 {
    counts.len() as u32 + std::ptr::null::<u8>().wrapping_add(0).is_null() as u32
    //~^ ERROR rydshift: memory accesses through raw pointers need an island, and `takes_a_map` cannot be one: its parameter `counts` is a `std::collections::HashMap<std::string::String, u32>`, which keeps its entries where their hashes put them, and a copy rebuilt on the other side puts them elsewhere
}

pub fn takes_a_set(seen: &HashSet<u8>) -> u32 {
    seen.len() as u32 + std::ptr::null::<u8>().wrapping_add(0).is_null() as u32
    //~^ ERROR rydshift: memory accesses through raw pointers need an island, and `takes_a_set` cannot be one: its parameter `seen` is a `&std::collections::HashSet<u8>`, and a `std::collections::HashSet<u8>` keeps its entries where their hashes put them, and a copy rebuilt on the other side puts them elsewhere
}

pub fn takes_a_state(state: RandomState) -> u32 {
    drop(state);
    std::ptr::null::<u8>().wrapping_add(0).is_null() as u32
    //~^ ERROR rydshift: memory accesses through raw pointers need an island, and `takes_a_state` cannot be one: its parameter `state` is a `std::hash::RandomState`, which hides the keys it hashes with, which only an island's standard library that rydshift compiles hands over
}
