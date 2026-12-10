//! A dependency's sealed map given and lent by island functions, its codec written into that
//! dependency: generic over a key the map orders, which its impls require to be ordered where
//! they read one and written where they give one, holding the dependency's own enum, and a type
//! of a third crate the dependency re-exports, named there by its own path, as toml names
//! toml_datetime's `Datetime`.

use fixtures_islands_hosted_dependency::value::{Stamp, Zone};
use fixtures_islands_hosted_dependency::{Entry, Map};

/// Makes a raw pointer, which is what sets the function around it aside.
macro_rules! set_aside {
    () => {
        let _ = std::ptr::null::<u8>().wrapping_add(0);
    };
}

/// A map of `count` counts, a stamp and a nested map, made in the island.
pub fn made(count: u64) -> Map<String, Entry> {
    set_aside!();
    let mut nested = Map::new();
    nested.insert(
        "at".to_owned(),
        Entry::Stamp(Stamp {
            seconds: 90,
            zone: Zone::Offset { minutes: -30 },
        }),
    );
    let mut map = Map::new();
    for index in 0..count {
        map.insert(format!("count{index}"), Entry::Count(index));
    }
    map.insert(
        "when".to_owned(),
        Entry::Stamp(Stamp {
            seconds: 7,
            zone: Zone::Utc,
        }),
    );
    map.insert("nested".to_owned(), Entry::Nested(nested));
    map
}

/// How many entries the map lent has.
pub fn counted(map: &Map<String, Entry>) -> usize {
    set_aside!();
    map.len()
}

/// A map keyed by numbers, which the island orders as it reads it.
pub fn by_number(map: Map<u32, Entry>) -> Map<u32, Entry> {
    set_aside!();
    let mut reversed = Map::new();
    if map.len() > 1 {
        reversed.insert(
            0,
            Entry::Count(u64::try_from(map.len()).unwrap_or(u64::MAX)),
        );
    }
    reversed
}

pub fn main() {
    let map = made(2);
    println!("{map:?}");
    println!("{} entries", counted(&map));
    let mut numbered = Map::new();
    numbered.insert(9, Entry::Count(1));
    numbered.insert(3, Entry::Count(2));
    println!("{:?}", by_number(numbered));
    println!("{:?}", by_number(Map::new()));
}
