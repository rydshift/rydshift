//! Covers: fixtures_islands::island_hosted.
//! A dependency's sealed map given and lent, its codec written into that dependency: generic over
//! a key it orders, holding a type of a third crate it re-exports, named by its own path. The dependency's enum crosses by itself too, reaching itself
//! through the map, and so do an enum of its generic over what its sealed maps hold, a struct with
//! an associated type of what it is generic over, its map of this crate's own types, and a sealed
//! type of the third crate, which this one reaches only through the dependency.

use fixtures_islands_hosted_dependency::value::{Mark, Stamp, Zone};
use fixtures_islands_hosted_dependency::{Entry, Group, Map, Measure};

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

/// A type of this crate, which another crate's map holds.
#[derive(Debug, Clone, PartialEq)]
struct Label {
    name: String,
    rank: u8,
}

/// One generic over what it holds.
#[derive(Debug, Clone, PartialEq)]
struct Pair<Held> {
    first: Held,
    second: Option<Held>,
}

/// An entry given back and lent by itself, which reaches itself through the map it holds.
fn nested(entry: Entry) -> Entry {
    set_aside!();
    let mut map = Map::new();
    map.insert("inner".to_owned(), entry);
    Entry::Nested(map)
}

fn grouped(group: Group<u16>) -> Group<u16> {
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

fn measured(measure: Measure<u16>) -> Measure<u16> {
    set_aside!();
    Measure {
        of: measure.of + 1,
        unit: format!("{}s", measure.unit),
    }
}

fn labelled(map: Map<String, Pair<Label>>) -> Map<String, Pair<Label>> {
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

fn marked(mark: Mark) -> Mark {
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

pub fn main() {
    println!("{:?}", made());
    let mut numbered = Map::new();
    numbered.insert(2, Entry::Count(0));
    numbered.insert(1, Entry::Count(0));
    println!("{}", counted(&numbered));
    nested_and_held();
}
