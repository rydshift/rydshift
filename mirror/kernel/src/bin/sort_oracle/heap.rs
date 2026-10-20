//! The heap cases: scripts of `BinaryHeap` operations, each step followed by the order the heap
//! holds its elements in, which `Debug` and iteration show.

use std::collections::BinaryHeap;
use std::io::{self, Write};
use std::panic::{AssertUnwindSafe, catch_unwind};

use crate::comparisons::{Mode, seen, start};
use crate::elements::{Element, Owned8};
use crate::support::{Generator, joined, message};

enum Step {
    Push(u32),
    Pop,
    Peek,
    Retain(u32),
    Extend(Vec<u32>),
    Append(Vec<u32>),
    IntoSorted,
}

impl Step {
    fn label(&self) -> String {
        match self {
            Step::Push(key) => format!("push:{key}"),
            Step::Pop => "pop".to_owned(),
            Step::Peek => "peek".to_owned(),
            Step::Retain(remainder) => format!("retain:{remainder}"),
            Step::Extend(keys) => format!("extend:{}", joined(keys)),
            Step::Append(keys) => format!("append:{}", joined(keys)),
            Step::IntoSorted => "sorted".to_owned(),
        }
    }
}

fn keys(generator: &mut Generator, count: u32, spread: u32) -> Vec<u32> {
    (0..count).map(|_| generator.draw() % spread).collect()
}

fn script(generator: &mut Generator) -> (Vec<u32>, Vec<Step>) {
    let spread = match generator.draw() % 3 {
        0 => 3,
        1 => 10,
        _ => 1000,
    };
    let first = generator.draw() % 40;
    let start = keys(generator, first, spread);
    let mut steps = Vec::new();
    for _ in 0..12 {
        steps.push(match generator.draw() % 8 {
            0 | 1 => Step::Push(generator.draw() % spread),
            2 | 3 => Step::Pop,
            4 => Step::Peek,
            5 => Step::Retain(generator.draw() % 3),
            6 => {
                let count = generator.draw() % 30;
                Step::Extend(keys(generator, count, spread))
            }
            _ => {
                let count = generator.draw() % 30;
                Step::Append(keys(generator, count, spread))
            }
        });
    }
    if generator.draw().is_multiple_of(2) {
        steps.push(Step::IntoSorted);
    }
    (start, steps)
}

fn layout(heap: &BinaryHeap<Owned8>) -> String {
    let ids: Vec<u32> = heap.iter().map(Element::id).collect();
    joined(&ids)
}

/// Runs the script, and says after each step what it gave and how the heap holds its elements.
fn run(start_keys: &[u32], steps: &[Step], mode: Mode) -> String {
    let mut next_id = 0;
    let mut made = |key: u32| {
        next_id += 1;
        Owned8::new(key, next_id - 1)
    };
    let initial: Vec<Owned8> = start_keys.iter().map(|key| made(*key)).collect();
    start(mode);
    let mut heap = BinaryHeap::new();
    let mut trace = Vec::new();
    let outcome = catch_unwind(AssertUnwindSafe(|| {
        heap = BinaryHeap::from(initial);
        trace.push(layout(&heap));
        for step in steps {
            let given = match step {
                Step::Push(key) => {
                    heap.push(made(*key));
                    String::new()
                }
                Step::Pop => heap
                    .pop()
                    .map_or("none".to_owned(), |value| value.id().to_string()),
                Step::Peek => heap
                    .peek()
                    .map_or("none".to_owned(), |value| value.id().to_string()),
                Step::Retain(remainder) => {
                    heap.retain(|value| value.key() % 3 != *remainder);
                    String::new()
                }
                Step::Extend(keys) => {
                    heap.extend(keys.iter().map(|key| made(*key)));
                    String::new()
                }
                Step::Append(keys) => {
                    let mut other: BinaryHeap<Owned8> = keys.iter().map(|key| made(*key)).collect();
                    heap.append(&mut other);
                    String::new()
                }
                Step::IntoSorted => {
                    let sorted = std::mem::take(&mut heap).into_sorted_vec();
                    let ids: Vec<u32> = sorted.iter().map(Element::id).collect();
                    joined(&ids)
                }
            };
            trace.push(format!("{given}|{}", layout(&heap)));
        }
    }));
    let outcome = match outcome {
        Ok(()) => "ok".to_owned(),
        Err(payload) => format!("panic:{}|{}", message(&*payload), layout(&heap)),
    };
    let (calls, hash) = seen();
    format!("{outcome}\t{calls}\t{hash}\t{}", trace.join(";"))
}

pub fn write_cases(out: &mut impl Write) -> io::Result<()> {
    let mut generator = Generator(0x6a09_e667);
    for case in 0..3000_u32 {
        let (start_keys, steps) = script(&mut generator);
        let mode = match case % 4 {
            0 | 1 => Mode::Keys,
            2 => Mode::Random(generator.draw() | 1),
            _ => Mode::PanicAt(u64::from(generator.draw() % 200) + 1),
        };
        let labels: Vec<String> = steps.iter().map(Step::label).collect();
        let result = run(&start_keys, &steps, mode);
        writeln!(
            out,
            "heap\t{}\tfrom:{}\t{}\t{result}",
            mode.label(),
            joined(&start_keys),
            labels.join(" "),
        )?;
    }
    Ok(())
}
