//! A dependency's sealed map given and lent by island functions, its codec written into that
//! dependency: generic over a key the map orders, which its impls require to be ordered where
//! they read one and written where they give one, holding the dependency's own enum, and a type
//! of a third crate the dependency re-exports, named there by its own path, as toml names
//! toml_datetime's `Datetime`. The dependency's enum crosses by itself too, reaching itself
//! through the map, and so do an enum of its generic over what its sealed maps hold, a struct with
//! an associated type of what it is generic over, its map of this crate's own types, and a sealed
//! type of the third crate, which this one reaches only through the dependency. The map holds
//! types of crates it does not know too, one of which another dependency's island also takes.

use fixtures_islands_dependency::{Wrapped, taken};
use fixtures_islands_hosted_dependency::value::{Mark, Stamp, Zone};
use fixtures_islands_hosted_dependency::{Entry, Group, Map, Measure};
use fixtures_islands_sealed_dependency::Sample;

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

/// A type of this crate, which another crate's map holds.
#[derive(Debug, Clone, PartialEq)]
pub struct Label {
    pub name: String,
    pub rank: u8,
}

/// One generic over what it holds.
#[derive(Debug, Clone, PartialEq)]
pub struct Pair<Held> {
    pub first: Held,
    pub second: Option<Held>,
}

/// An entry given back and lent by itself, which reaches itself through the map it holds.
pub fn nested(entry: Entry) -> Entry {
    set_aside!();
    let mut map = Map::new();
    map.insert("inner".to_owned(), entry);
    Entry::Nested(map)
}

pub fn grouped(group: Group<u16>) -> Group<u16> {
    set_aside!();
    let mut map = Map::new();
    map.insert(1, 10);
    match group {
        Group::Held(held) => {
            map.insert(2, held);
            Group::One(map)
        }
        Group::One(one) => Group::Many(vec![map, one]),
        many => Group::Nested(Box::new(many)),
    }
}

pub fn measured(measure: Measure<u16>) -> Measure<u16> {
    set_aside!();
    Measure {
        of: measure.of + 1,
        unit: format!("{}s", measure.unit),
    }
}

pub fn labelled(map: Map<String, Pair<Label>>) -> Map<String, Pair<Label>> {
    set_aside!();
    let mut labelled = map;
    labelled.insert(
        "island".to_owned(),
        Pair {
            first: Label {
                name: "made".to_owned(),
                rank: 0,
            },
            second: None,
        },
    );
    labelled
}

pub fn marked(mark: Mark) -> Mark {
    set_aside!();
    Mark::new(mark.at + 1, &format!("{}, island", mark.by()))
}

fn nested_and_held() {
    println!("{:?}", nested(nested(Entry::Count(3))));
    let mut group = Group::Held(5);
    for _ in 0..3 {
        group = grouped(group);
        println!("{group:?}");
    }
    println!(
        "{:?}",
        measured(Measure {
            of: 2,
            unit: "metre".to_owned(),
        })
    );
    let mut labels = Map::new();
    labels.insert(
        "program".to_owned(),
        Pair {
            first: Label {
                name: "first".to_owned(),
                rank: 1,
            },
            second: Some(Label {
                name: "second".to_owned(),
                rank: 2,
            }),
        },
    );
    println!("{:?}", labelled(labels));
    let mark = marked(Mark::new(8, "program"));
    println!("{mark:?} {}", mark.by());
}

/// A map of one crate holding a sealed type of another, where neither crate knows the other.
pub fn sampled(samples: Map<String, Sample>) -> Map<String, Sample> {
    set_aside!();
    let mut sampled = samples;
    sampled.insert("island".to_owned(), Sample::new(4));
    sampled
}

/// One holding a type of a crate that knows the map's, which does not know it.
pub fn wrapped(map: Map<u8, Wrapped<Sample>>) -> Map<u8, Wrapped<Sample>> {
    set_aside!();
    let mut wrapped = map;
    wrapped.insert(0, Wrapped(Sample::new(6).take()));
    wrapped
}

fn strangers() {
    let mut samples = Map::new();
    samples.insert("program".to_owned(), Sample::new(3));
    println!("{:?}", taken(sampled(samples), &["dependency"]));
    let mut map = Map::new();
    map.insert(1, Wrapped(Sample::new(5)));
    println!("{:?}", wrapped(map));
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
    nested_and_held();
    strangers();
}
