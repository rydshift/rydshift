//! Cases of a `BTreeSet`: what a map's cases do, and the operations of two sets, each of which
//! picks how it compares by the sets' lengths and ends.

use std::collections::BTreeSet;
use std::io::{self, Write};
use std::panic::{AssertUnwindSafe, catch_unwind};

use crate::comparisons::{KEY_CALL, Mode, log, seen, start};
use crate::keys::{Key, Probe};
use crate::support::{Generator, joined, message, summary};

/// What a set operation does with the other set.
#[derive(Clone, Copy)]
pub enum Pairing {
    Union,
    Intersection,
    Difference,
    SymmetricDifference,
    Subset,
    Superset,
    Disjoint,
    Equal,
}

impl Pairing {
    fn label(self) -> &'static str {
        match self {
            Pairing::Union => "u",
            Pairing::Intersection => "n",
            Pairing::Difference => "d",
            Pairing::SymmetricDifference => "y",
            Pairing::Subset => "b",
            Pairing::Superset => "p",
            Pairing::Disjoint => "j",
            Pairing::Equal => "=",
        }
    }
}

pub enum Operation {
    Insert(u32, u32),
    Remove(u32),
    Contains(u32),
    /// An operation with a set of these elements.
    Paired(Pairing, Vec<(u32, u32)>),
    Range(u32, u32),
    SplitOff(u32),
    Append(Vec<(u32, u32)>),
    Retain(u32),
    PopFirst,
    FromIter(Vec<(u32, u32)>),
}

fn elements_label(elements: &[(u32, u32)]) -> String {
    elements
        .iter()
        .map(|(key, id)| format!("{key}:{id}"))
        .collect::<Vec<String>>()
        .join(";")
}

impl Operation {
    fn label(&self) -> String {
        match self {
            Operation::Insert(key, id) => format!("i{key}:{id}"),
            Operation::Remove(key) => format!("r{key}"),
            Operation::Contains(key) => format!("c{key}"),
            Operation::Paired(pairing, elements) => {
                format!("{}{}", pairing.label(), elements_label(elements))
            }
            Operation::Range(start, end) => format!("R{start}:{end}"),
            Operation::SplitOff(key) => format!("s{key}"),
            Operation::Append(elements) => format!("a{}", elements_label(elements)),
            Operation::Retain(modulus) => format!("k{modulus}"),
            Operation::PopFirst => "P".to_owned(),
            Operation::FromIter(elements) => format!("f{}", elements_label(elements)),
        }
    }
}

type Set = BTreeSet<Key>;

fn ids<'a>(elements: impl Iterator<Item = &'a Key>) -> Vec<u32> {
    elements.map(|key| key.probe.id).collect()
}

/// A set of `elements`, gathered as `FromIterator` gathers them.
fn gathered(elements: &[(u32, u32)]) -> Set {
    elements
        .iter()
        .map(|(key, id)| Key::new(*key, *id))
        .collect()
}

fn apply(set: &mut Set, operation: &Operation) -> String {
    match operation {
        Operation::Insert(key, id) => set.insert(Key::new(*key, *id)).to_string(),
        Operation::Remove(key) => set.remove(&Probe::search(*key)).to_string(),
        Operation::Contains(key) => set.contains(&Probe::search(*key)).to_string(),
        Operation::Paired(pairing, elements) => {
            let other = gathered(elements);
            match pairing {
                Pairing::Union => summary(&ids(set.union(&other))),
                Pairing::Intersection => summary(&ids(set.intersection(&other))),
                Pairing::Difference => summary(&ids(set.difference(&other))),
                Pairing::SymmetricDifference => summary(&ids(set.symmetric_difference(&other))),
                Pairing::Subset => set.is_subset(&other).to_string(),
                Pairing::Superset => set.is_superset(&other).to_string(),
                Pairing::Disjoint => set.is_disjoint(&other).to_string(),
                Pairing::Equal => (*set == other).to_string(),
            }
        }
        Operation::Range(start, end) => {
            summary(&ids(set.range(Probe::search(*start)..=Probe::search(*end))))
        }
        Operation::SplitOff(key) => {
            let split = set.split_off(&Probe::search(*key));
            summary(&ids(split.iter()))
        }
        Operation::Append(elements) => {
            let mut other = gathered(elements);
            set.append(&mut other);
            set.len().to_string()
        }
        Operation::Retain(modulus) => {
            set.retain(|key| {
                log(KEY_CALL);
                log(key.probe.id);
                key.probe.id % modulus != 0
            });
            set.len().to_string()
        }
        Operation::PopFirst => set
            .pop_first()
            .map_or("-".to_owned(), |key| key.probe.id.to_string()),
        Operation::FromIter(elements) => {
            *set = gathered(elements);
            set.len().to_string()
        }
    }
}

fn some_elements(generator: &mut Generator, next_id: &mut u32, keys: u32) -> Vec<(u32, u32)> {
    let count = generator.draw() % 60;
    (0..count)
        .map(|_| {
            *next_id = next_id.saturating_add(1);
            (generator.draw() % keys, *next_id)
        })
        .collect()
}

fn operations(generator: &mut Generator, count: u32, keys: u32) -> Vec<Operation> {
    let mut next_id = 0_u32;
    let mut drawn = Vec::new();
    for _ in 0..count {
        let key = generator.draw() % keys;
        let choice = generator.draw() % 100;
        let operation = if choice < 45 {
            next_id = next_id.saturating_add(1);
            Operation::Insert(key, next_id)
        } else if choice < 58 {
            Operation::Remove(key)
        } else if choice < 62 {
            Operation::Contains(key)
        } else if choice < 82 {
            let pairing = match generator.draw() % 8 {
                0 => Pairing::Union,
                1 => Pairing::Intersection,
                2 => Pairing::Difference,
                3 => Pairing::SymmetricDifference,
                4 => Pairing::Subset,
                5 => Pairing::Superset,
                6 => Pairing::Disjoint,
                _ => Pairing::Equal,
            };
            Operation::Paired(pairing, some_elements(generator, &mut next_id, keys))
        } else if choice < 86 {
            Operation::Range(key, generator.draw() % keys)
        } else if choice < 88 {
            Operation::SplitOff(key)
        } else if choice < 91 {
            Operation::Append(some_elements(generator, &mut next_id, keys))
        } else if choice < 93 {
            Operation::Retain(generator.draw() % 4 + 2)
        } else if choice < 97 {
            Operation::PopFirst
        } else {
            Operation::FromIter(some_elements(generator, &mut next_id, keys))
        };
        drawn.push(operation);
    }
    drawn
}

fn run(out: &mut impl Write, run_operations: &[Operation], mode: Mode) -> io::Result<()> {
    start(mode);
    let mut set: Set = BTreeSet::new();
    let mut given = Vec::new();
    let mut outcome = "ok".to_owned();
    for operation in run_operations {
        match catch_unwind(AssertUnwindSafe(|| apply(&mut set, operation))) {
            Ok(gave) => given.push(gave),
            Err(payload) => {
                outcome = format!("panic:{}", message(payload.as_ref()));
                break;
            }
        }
    }
    let held = ids(set.iter());
    drop(set);
    let (calls, hash) = seen();
    let labels: Vec<String> = run_operations.iter().map(Operation::label).collect();
    writeln!(
        out,
        "set|{}|{}|{}|{calls}|{hash}|{}|{outcome}",
        mode.label(),
        labels.join(","),
        given.join(","),
        joined(&held),
    )
}

pub fn write_cases(out: &mut impl Write) -> io::Result<()> {
    let mut generator = Generator(0x85eb_ca6b);
    for case in 0..1000_u32 {
        let count = 10 + generator.draw() % 200;
        let keys = 8 + generator.draw() % 200;
        let drawn = operations(&mut generator, count, keys);
        let mode = match case % 10 {
            0 => Mode::Random(generator.draw() | 1),
            1 | 2 => Mode::PanicAt(u64::from(generator.draw() % 3000) + 1),
            _ => Mode::Keys,
        };
        run(out, &drawn, mode)?;
    }
    Ok(())
}
