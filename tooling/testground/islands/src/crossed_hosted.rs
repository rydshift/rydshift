//! Covers: fixtures_islands::island_hosted.
//! A dependency's sealed map given and lent, its codec written into that dependency: generic over
//! a key it orders, holding a type of a third crate it re-exports, named by its own path.

use fixtures_islands_hosted_dependency::value::{Stamp, Zone};
use fixtures_islands_hosted_dependency::{Entry, Map};

use crate::aside::set_aside;

fn made() -> Map<String, Entry> {
    set_aside!();
    let mut map = Map::new();
    map.insert(
        "at".to_owned(),
        Entry::Stamp(Stamp {
            seconds: 5,
            zone: Zone::Offset { minutes: 60 },
        }),
    );
    map.insert("n".to_owned(), Entry::Count(1));
    map
}

fn counted(map: &Map<u32, Entry>) -> usize {
    set_aside!();
    map.len()
}

pub fn main() {
    println!("{:?}", made());
    let mut numbered = Map::new();
    numbered.insert(2, Entry::Count(0));
    numbered.insert(1, Entry::Count(0));
    println!("{}", counted(&numbered));
}
