//! The slice cases: every sort, selection and sortedness check, on keys of each pattern, for
//! each element type, with comparisons that order, that answer at random, and that panic.

use std::cmp::Ordering;
use std::io::{self, Write};
use std::panic::{AssertUnwindSafe, catch_unwind};

use crate::comparisons::{KEY_CALL, KEY_DROP, Mode, compare, log, seen, start};
use crate::elements::{
    Cells, Copy8, Copy12, Copy16, Copy24, Copy84, Copy88, Copy96, Copy104, Element, Owned8,
    Owned16, Owned88, Owned104, Small,
};
use crate::support::{Generator, joined, message, summary};

/// The key `sort_by_cached_key` makes of an element, which logs its drop.
struct Key {
    key: u32,
    id: u32,
}

impl Drop for Key {
    fn drop(&mut self) {
        log(KEY_DROP);
        log(self.id);
    }
}

impl PartialEq for Key {
    fn eq(&self, other: &Self) -> bool {
        self.id == other.id
    }
}

impl Eq for Key {}

impl PartialOrd for Key {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Key {
    fn cmp(&self, other: &Self) -> Ordering {
        compare((self.key, self.id), (other.key, other.id))
    }
}

#[derive(Clone, Copy)]
enum Operation {
    Stable,
    Unstable,
    Select(usize),
    IsSorted,
    Cached,
}

impl Operation {
    fn label(self) -> String {
        match self {
            Operation::Stable => "stable".to_owned(),
            Operation::Unstable => "unstable".to_owned(),
            Operation::Select(index) => format!("select:{index}"),
            Operation::IsSorted => "is_sorted".to_owned(),
            // The pairs of a key and a position it sorts, with a `u32` position and with a
            // `usize` one: it picks the smaller.
            Operation::Cached => format!(
                "cached:{}:{}",
                size_of::<(Key, u32)>(),
                size_of::<(Key, usize)>()
            ),
        }
    }
}

/// Runs `operation` on elements of `keys` and says how it ended, how many comparisons it made
/// and their hash, and the ids in the order it left them (hashed past 300).
fn run<E: Element + Ord>(operation: Operation, keys: &[u32], mode: Mode) -> String {
    let mut values: Vec<E> = keys
        .iter()
        .zip(0..)
        .map(|(key, id)| E::new(*key, id))
        .collect();
    start(mode);
    let outcome = catch_unwind(AssertUnwindSafe(|| match operation {
        Operation::Stable => {
            values.sort();
            "ok".to_owned()
        }
        Operation::Unstable => {
            values.sort_unstable();
            "ok".to_owned()
        }
        Operation::Select(index) => {
            values.select_nth_unstable(index);
            "ok".to_owned()
        }
        Operation::IsSorted => values.is_sorted().to_string(),
        Operation::Cached => {
            values.sort_by_cached_key(|value| {
                log(KEY_CALL);
                log(value.id());
                Key {
                    key: value.key(),
                    id: value.id(),
                }
            });
            "ok".to_owned()
        }
    }));
    let outcome = outcome.unwrap_or_else(|payload| format!("panic:{}", message(&*payload)));
    let (calls, hash) = seen();
    let ids: Vec<u32> = values.iter().map(Element::id).collect();
    format!("{outcome}\t{calls}\t{hash}\t{}", summary(&ids))
}

/// The key sets every type is sorted with, by length and pattern.
pub fn key_sets() -> Vec<Vec<u32>> {
    let lengths = (0..=48)
        .chain((50..=200).step_by(7))
        .chain([256, 500, 1000, 2049, 5000]);
    let mut generator = Generator(0x9e37_79b9);
    let mut sets = Vec::new();
    for length in lengths {
        for pattern in 0..6 {
            sets.push(
                (0..length)
                    .map(|index: u32| match pattern {
                        0 => generator.draw() % 65_536,
                        1 => generator.draw() % 4,
                        2 => 7,
                        3 => index,
                        4 => length - index,
                        _ => index % 7,
                    })
                    .collect(),
            );
        }
    }
    sets
}

fn operations(length: usize) -> Vec<Operation> {
    let mut operations = vec![Operation::Stable, Operation::Unstable];
    operations.push(Operation::Select(0));
    if length > 2 {
        operations.push(Operation::Select(length / 3));
        operations.push(Operation::Select(length - 1));
    }
    operations.push(Operation::IsSorted);
    operations.push(Operation::Cached);
    operations
}

fn write_type<E: Element + Ord>(out: &mut impl Write, sets: &[Vec<u32>]) -> io::Result<()> {
    let label = format!(
        "{}\t{}\t{}\t{}",
        E::NAME,
        size_of::<E>(),
        E::COPY,
        E::FREEZE
    );
    let mut seed: u32 = 1;
    for (set, keys) in sets.iter().enumerate() {
        let mut modes = vec![Mode::Keys];
        // The comparisons that answer at random or panic are tried on random keys only.
        if set % 6 == 0 && keys.len() <= 200 {
            seed = seed.wrapping_mul(747_796_405).wrapping_add(2_891_336_453);
            modes.push(Mode::Random(seed | 1));
            let length = u64::try_from(keys.len()).unwrap_or(u64::MAX);
            for call in [
                1,
                3,
                length,
                length.saturating_mul(2),
                length.saturating_mul(5),
            ] {
                modes.push(Mode::PanicAt(call.max(1)));
            }
        }
        for mode in modes {
            for operation in operations(keys.len()) {
                let result = run::<E>(operation, keys, mode);
                writeln!(
                    out,
                    "sort\t{set}\t{label}\t{}\t{}\t{result}",
                    operation.label(),
                    mode.label()
                )?;
            }
        }
    }
    Ok(())
}

pub fn write_cases(out: &mut impl Write) -> io::Result<()> {
    let sets = key_sets();
    for keys in &sets {
        writeln!(out, "keys\t{}", joined(keys))?;
    }
    write_type::<Small>(out, &sets)?;
    write_type::<Copy8>(out, &sets)?;
    write_type::<Copy12>(out, &sets)?;
    write_type::<Copy16>(out, &sets)?;
    write_type::<Copy24>(out, &sets)?;
    write_type::<Copy84>(out, &sets)?;
    write_type::<Copy88>(out, &sets)?;
    write_type::<Copy96>(out, &sets)?;
    write_type::<Copy104>(out, &sets)?;
    write_type::<Owned8>(out, &sets)?;
    write_type::<Owned16>(out, &sets)?;
    write_type::<Owned88>(out, &sets)?;
    write_type::<Owned104>(out, &sets)?;
    write_type::<Cells<0>>(out, &sets)?;
    write_type::<Cells<24>>(out, &sets)?;
    // Past eight megabytes of elements the stable sort's scratch holds only half of them.
    let mut generator = Generator(0x2545_f491);
    let large: Vec<u32> = (0..80_000).map(|_| generator.draw() % 65_536).collect();
    writeln!(out, "keys\t{}", joined(&large))?;
    let set = sets.len();
    for operation in [Operation::Stable, Operation::Unstable] {
        let label = format!(
            "{}\t{}\t{}\t{}",
            Copy104::NAME,
            size_of::<Copy104>(),
            true,
            true
        );
        let result = run::<Copy104>(operation, &large, Mode::Keys);
        writeln!(
            out,
            "sort\t{set}\t{label}\t{}\tkeys\t{result}",
            operation.label()
        )?;
    }
    Ok(())
}
