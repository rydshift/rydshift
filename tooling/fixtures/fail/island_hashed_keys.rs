//@ backend: typescript
//@ flags: --islands
// A hash map or set crosses to an island as its entries, which the other side hashes and
// compares again as it rebuilds the collection: a key the program hashes or compares with code
// of its own would run that code where the program does not.

use std::collections::{HashMap, HashSet};

#[derive(Hash, PartialEq, Eq)]
pub struct Name(pub String);

pub fn takes_names(names: HashMap<Name, u32>) -> u32 {
    names.len() as u32 + std::ptr::null::<u8>().wrapping_add(0).is_null() as u32
    //~^ ERROR rydshift: memory accesses through raw pointers need an island, and `takes_names` cannot be one: its parameter `names` is a `std::collections::HashMap<Name, u32>`, and a `Name` is compared or hashed by code of the program, which rebuilding the collection on the other side would call again
}

pub fn gives_names() -> HashSet<Name> {
    let _ = std::ptr::null::<u8>().wrapping_add(0);
    //~^ ERROR rydshift: memory accesses through raw pointers need an island, and `gives_names` cannot be one: it returns a `std::collections::HashSet<Name>`, and a `Name` is compared or hashed by code of the program, which rebuilding the collection on the other side would call again
    HashSet::new()
}
