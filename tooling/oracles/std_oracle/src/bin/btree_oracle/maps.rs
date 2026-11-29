//! Cases of a `BTreeMap`: a run of operations on one map, which grow it deep enough to split,
//! merge and steal at every level, with comparisons that order, answer at random and panic.

use std::collections::BTreeMap;
use std::io::{self, Write};
use std::panic::{AssertUnwindSafe, catch_unwind};

use crate::comparisons::{KEY_CALL, Mode, log, seen, start};
use crate::keys::{Key, Probe, Value};
use crate::support::{Generator, joined, message, summary};

/// One operation of a case, as the replay reads it back.
pub enum Operation {
    Insert(u32, u32),
    Remove(u32),
    Get(u32),
    Contains(u32),
    OrInsertWith(u32, u32),
    /// A range from a key, to a key, inclusive or not.
    Range(Option<u32>, Option<(u32, bool)>),
    SplitOff(u32),
    Append(Vec<(u32, u32)>),
    /// Keeps the pairs whose id is not a multiple of this.
    Retain(u32),
    PopFirst,
    PopLast,
    FromIter(Vec<(u32, u32)>),
    Clone,
    Clear,
}

fn pairs_label(pairs: &[(u32, u32)]) -> String {
    pairs
        .iter()
        .map(|(key, id)| format!("{key}:{id}"))
        .collect::<Vec<String>>()
        .join(";")
}

impl Operation {
    pub fn label(&self) -> String {
        match self {
            Operation::Insert(key, id) => format!("i{key}:{id}"),
            Operation::Remove(key) => format!("r{key}"),
            Operation::Get(key) => format!("g{key}"),
            Operation::Contains(key) => format!("c{key}"),
            Operation::OrInsertWith(key, id) => format!("e{key}:{id}"),
            Operation::Range(start, end) => {
                let start = start.map_or(String::new(), |key| key.to_string());
                let end = end.map_or(String::new(), |(key, inclusive)| {
                    format!("{}{key}", if inclusive { "=" } else { "" })
                });
                format!("R{start}:{end}")
            }
            Operation::SplitOff(key) => format!("s{key}"),
            Operation::Append(pairs) => format!("a{}", pairs_label(pairs)),
            Operation::Retain(modulus) => format!("k{modulus}"),
            Operation::PopFirst => "p".to_owned(),
            Operation::PopLast => "q".to_owned(),
            Operation::FromIter(pairs) => format!("f{}", pairs_label(pairs)),
            Operation::Clone => "l".to_owned(),
            Operation::Clear => "x".to_owned(),
        }
    }
}

type Map = BTreeMap<Key, Value>;

fn ids(map: &Map) -> Vec<u32> {
    map.keys().map(|key| key.probe.id).collect()
}

fn built(pairs: &[(u32, u32)]) -> Vec<(Key, Value)> {
    pairs
        .iter()
        .map(|(key, id)| (Key::new(*key, *id), Value::new(*id)))
        .collect()
}

/// The id of a pair a map gave back, which is dropped: its key, then its value.
fn dropped((key, value): (Key, Value)) -> u32 {
    let id = key.probe.id;
    drop(key);
    drop(value);
    id
}

/// Runs `operation`, and says what it gave.
fn apply(map: &mut Map, operation: &Operation) -> String {
    let found = |value: Option<u32>| value.map_or("-".to_owned(), |id| id.to_string());
    match operation {
        Operation::Insert(key, id) => found(
            map.insert(Key::new(*key, *id), Value::new(*id))
                .map(|old| old.id),
        ),
        Operation::Remove(key) => found(map.remove(&Probe::search(*key)).map(|old| old.id)),
        Operation::Get(key) => found(map.get(&Probe::search(*key)).map(|value| value.id)),
        Operation::Contains(key) => map.contains_key(&Probe::search(*key)).to_string(),
        Operation::OrInsertWith(key, id) => map
            .entry(Key::new(*key, *id))
            .or_insert_with(|| Value::new(*id))
            .id
            .to_string(),
        Operation::Range(start, end) => {
            let in_range: Vec<u32> = match (start, end) {
                (Some(start), Some((end, true))) => map
                    .range(Probe::search(*start)..=Probe::search(*end))
                    .map(|(key, _)| key.probe.id)
                    .collect(),
                (Some(start), Some((end, false))) => map
                    .range(Probe::search(*start)..Probe::search(*end))
                    .map(|(key, _)| key.probe.id)
                    .collect(),
                (Some(start), None) => map
                    .range(Probe::search(*start)..)
                    .map(|(key, _)| key.probe.id)
                    .collect(),
                (None, Some((end, true))) => map
                    .range(..=Probe::search(*end))
                    .map(|(key, _)| key.probe.id)
                    .collect(),
                (None, Some((end, false))) => map
                    .range(..Probe::search(*end))
                    .map(|(key, _)| key.probe.id)
                    .collect(),
                (None, None) => map
                    .range::<Probe, _>(..)
                    .map(|(key, _)| key.probe.id)
                    .collect(),
            };
            summary(&in_range)
        }
        Operation::SplitOff(key) => {
            let split = map.split_off(&Probe::search(*key));
            summary(&ids(&split))
        }
        Operation::Append(pairs) => {
            let mut other: Map = BTreeMap::new();
            for (key, value) in built(pairs) {
                other.insert(key, value);
            }
            map.append(&mut other);
            map.len().to_string()
        }
        Operation::Retain(modulus) => {
            map.retain(|key, _| {
                log(KEY_CALL);
                log(key.probe.id);
                key.probe.id % modulus != 0
            });
            map.len().to_string()
        }
        Operation::PopFirst => found(map.pop_first().map(dropped)),
        Operation::PopLast => found(map.pop_last().map(dropped)),
        Operation::FromIter(pairs) => {
            *map = built(pairs).into_iter().collect();
            map.len().to_string()
        }
        Operation::Clone => {
            *map = map.clone();
            map.len().to_string()
        }
        Operation::Clear => {
            map.clear();
            "0".to_owned()
        }
    }
}

fn some_pairs(
    generator: &mut Generator,
    next_id: &mut u32,
    count: u32,
    keys: u32,
) -> Vec<(u32, u32)> {
    (0..count)
        .map(|_| {
            *next_id = next_id.saturating_add(1);
            (generator.draw() % keys, *next_id)
        })
        .collect()
}

/// A run of operations, drawn so that the map grows, shrinks and is rebuilt.
fn operations(generator: &mut Generator, count: u32, keys: u32) -> Vec<Operation> {
    let mut next_id = 0_u32;
    let mut drawn = Vec::new();
    for _ in 0..count {
        let key = generator.draw() % keys;
        let choice = generator.draw() % 100;
        let operation = if choice < 45 {
            next_id = next_id.saturating_add(1);
            Operation::Insert(key, next_id)
        } else if choice < 65 {
            Operation::Remove(key)
        } else if choice < 70 {
            Operation::Get(key)
        } else if choice < 73 {
            Operation::Contains(key)
        } else if choice < 77 {
            next_id = next_id.saturating_add(1);
            Operation::OrInsertWith(key, next_id)
        } else if choice < 83 {
            let other = generator.draw() % keys;
            let shape = generator.draw() % 6;
            match shape {
                0 => Operation::Range(Some(key), Some((other, true))),
                1 => Operation::Range(Some(key), Some((other, false))),
                2 => Operation::Range(Some(key), None),
                3 => Operation::Range(None, Some((other, true))),
                4 => Operation::Range(None, Some((other, false))),
                _ => Operation::Range(None, None),
            }
        } else if choice < 85 {
            Operation::SplitOff(key)
        } else if choice < 88 {
            let size = generator.draw() % 40;
            Operation::Append(some_pairs(generator, &mut next_id, size, keys))
        } else if choice < 90 {
            Operation::Retain(generator.draw() % 4 + 2)
        } else if choice < 93 {
            Operation::PopFirst
        } else if choice < 96 {
            Operation::PopLast
        } else if choice < 98 {
            let size = generator.draw() % 120;
            Operation::FromIter(some_pairs(generator, &mut next_id, size, keys))
        } else if choice < 99 {
            Operation::Clone
        } else {
            Operation::Clear
        };
        drawn.push(operation);
    }
    drawn
}

/// Runs the operations on a new map, and writes the case.
fn run(out: &mut impl Write, run_operations: &[Operation], mode: Mode) -> io::Result<()> {
    start(mode);
    let mut map: Map = BTreeMap::new();
    let mut given = Vec::new();
    let mut outcome = "ok".to_owned();
    for operation in run_operations {
        match catch_unwind(AssertUnwindSafe(|| apply(&mut map, operation))) {
            Ok(gave) => given.push(gave),
            Err(payload) => {
                outcome = format!("panic:{}", message(payload.as_ref()));
                break;
            }
        }
    }
    let held = ids(&map);
    drop(map);
    let (calls, hash) = seen();
    let labels: Vec<String> = run_operations.iter().map(Operation::label).collect();
    writeln!(
        out,
        "map|{}|{}|{}|{calls}|{hash}|{}|{outcome}",
        mode.label(),
        labels.join(","),
        given.join(","),
        joined(&held),
    )
}

pub fn write_cases(out: &mut impl Write) -> io::Result<()> {
    let mut generator = Generator(0x9e37_79b9);
    for case in 0..1500_u32 {
        let count = 20 + generator.draw() % 400;
        let keys = 8 + generator.draw() % 300;
        let drawn = operations(&mut generator, count, keys);
        let mode = match case % 10 {
            0 => Mode::Random(generator.draw() | 1),
            1 | 2 => Mode::PanicAt(u64::from(generator.draw() % 4000) + 1),
            _ => Mode::Keys,
        };
        run(out, &drawn, mode)?;
    }
    Ok(())
}
