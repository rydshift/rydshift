//! Covers: fixtures_islands::island_layouts, fixtures_islands::island_output.
//! What an island answers and writes: layout queries in island functions, answered for the
//! island's own target, of integers, floats, tuples, arrays, `repr(C)`, reordered and nested
//! records, an enum and options with niches, field offsets, values' sizes and a `Layout`; and its
//! output, one stream with the program's on each of standard output and error, a line one side
//! leaves open finished by the other in the order they wrote, long, wide and split characters.

use crate::aside::through_memory;
use std::alloc::Layout;
use std::io::Write;
use std::mem::{align_of, align_of_val, offset_of, size_of, size_of_val};
use std::num::NonZeroU32;

#[repr(C)]
struct Record {
    tag: u8,
    count: u32,
    total: u64,
    flag: bool,
}

struct Reordered {
    first: u8,
    second: u64,
    third: u16,
}

#[repr(C)]
struct Nested {
    lead: u16,
    record: Record,
}

enum Shape {
    Empty,
    Circle(f64),
    Rectangle { width: f32, height: f32 },
}

fn size(kind: u8) -> u32 {
    let bytes = match kind {
        0 => size_of::<u8>(),
        1 => size_of::<u64>(),
        2 => size_of::<i128>(),
        3 => size_of::<f32>(),
        4 => size_of::<bool>(),
        5 => size_of::<char>(),
        6 => size_of::<()>(),
        7 => size_of::<[u16; 7]>(),
        8 => size_of::<(u8, u32)>(),
        9 => size_of::<(u64, u8)>(),
        10 => size_of::<Record>(),
        11 => size_of::<Reordered>(),
        12 => size_of::<Nested>(),
        13 => size_of::<Shape>(),
        14 => size_of::<Option<u32>>(),
        15 => size_of::<Option<bool>>(),
        16 => size_of::<Option<char>>(),
        17 => size_of::<Option<NonZeroU32>>(),
        18 => size_of::<[Record; 3]>(),
        _ => 0,
    };
    bytes as u32
}

fn alignment(kind: u8) -> u32 {
    let bytes = match kind {
        0 => align_of::<u16>(),
        1 => align_of::<u64>(),
        2 => align_of::<i128>(),
        3 => align_of::<f64>(),
        4 => align_of::<Record>(),
        5 => align_of::<Reordered>(),
        6 => align_of::<Shape>(),
        7 => align_of::<[u16; 7]>(),
        8 => align_of::<Option<u64>>(),
        _ => 0,
    };
    bytes as u32
}

fn field(index: u8) -> u32 {
    let bytes = match index {
        0 => offset_of!(Record, tag),
        1 => offset_of!(Record, count),
        2 => offset_of!(Record, total),
        3 => offset_of!(Record, flag),
        4 => offset_of!(Nested, record),
        5 => offset_of!(Nested, record.total),
        6 => offset_of!((u8, u64), 1),
        _ => 0,
    };
    bytes as u32
}

fn of_values(count: u8) -> u32 {
    let numbers = [7_u16; 9];
    let part = &numbers[..usize::from(count).min(9)];
    let text = "caf\u{e9}";
    let record = Record {
        tag: 1,
        count: 2,
        total: 3,
        flag: true,
    };
    let sizes = size_of_val(part) + size_of_val(text) + size_of_val(&record);
    let alignments = align_of_val(part) + align_of_val(text) + align_of_val(&record);
    (sizes * 100 + alignments) as u32
}

fn as_a_layout(elements: u8) -> u32 {
    let one = Layout::new::<Record>();
    let several = Layout::array::<u32>(usize::from(elements)).map_or(0, |layout| layout.size());
    (one.size() * 10_000 + one.align() * 1_000 + several) as u32
}

/// What the fields hold, so that each is read.
fn held() -> u32 {
    let reordered = Reordered {
        first: 1,
        second: 2,
        third: 3,
    };
    let nested = Nested {
        lead: 4,
        record: Record {
            tag: 5,
            count: 6,
            total: 7,
            flag: false,
        },
    };
    let mut area = 0.0;
    for shape in &[
        Shape::Empty,
        Shape::Circle(1.5),
        Shape::Rectangle {
            width: 2.0,
            height: 4.0,
        },
    ] {
        area += match shape {
            Shape::Empty => 0.0,
            Shape::Circle(radius) => radius * radius,
            Shape::Rectangle { width, height } => f64::from(width * height),
        };
    }
    let record = &nested.record;
    let fields = u64::from(reordered.first)
        + reordered.second
        + u64::from(reordered.third)
        + u64::from(nested.lead)
        + u64::from(record.tag)
        + u64::from(record.count)
        + record.total
        + u64::from(record.flag);
    fields as u32 * size_of::<u8>() as u32 + area as u32
}

fn line(count: u32) {
    println!("island line {}", through_memory!(count));
}

fn open(count: u32) {
    print!("island start {} ", through_memory!(count));
}

fn close(count: u32) {
    println!("island end {}", through_memory!(count));
}

fn warn(code: u32) {
    eprintln!("island warning {}", through_memory!(code));
}

fn open_warning(code: u32) {
    eprint!("island warning {} ", through_memory!(code));
}

fn rows(count: u32) {
    for row in 0..through_memory!(count) {
        println!("row {row} of {count}: {}", "x".repeat((row % 70) as usize));
    }
}

fn long_line(length: u32) {
    println!("{}", "y".repeat(through_memory!(length) as usize));
}

fn wide_text(times: u32) {
    for _ in 0..through_memory!(times) {
        println!("gr\u{f6}\u{df}e \u{2192} \u{5927}\u{304d}\u{3055} \u{1F600}");
    }
}

/// Writes one character of two bytes in two writes, flushed apart.
fn split_character(times: u32) -> u32 {
    let mut failed = 0;
    for _ in 0..through_memory!(times) {
        let mut output = std::io::stdout();
        let steps = [
            output.write_all(&[0xC3]),
            output.flush(),
            output.write_all(&[0xA9, b'\n']),
        ];
        failed += steps.iter().filter(|step| step.is_err()).count() as u32;
    }
    failed
}

fn both(count: u32) {
    println!("island out {}", through_memory!(count));
    eprintln!("island err {count}");
}

pub fn main() {
    println!("{:?}", (0..20).map(size).collect::<Vec<u32>>());
    println!(
        "{:?} {:?}",
        (0..10).map(alignment).collect::<Vec<u32>>(),
        (0..8).map(field).collect::<Vec<u32>>()
    );
    println!(
        "{} {} {} {} {} {}",
        of_values(0),
        of_values(4),
        of_values(200),
        as_a_layout(0),
        as_a_layout(5),
        held()
    );
    println!("program line");
    line(1);
    print!("program start ");
    open(2);
    print!("program middle ");
    close(2);
    open(3);
    println!("closed by the program");
    print!("opened by the program, ");
    line(4);
    warn(5);
    eprintln!("program warning");
    open_warning(6);
    eprintln!("closed by the program");
    eprint!("opened by the program, ");
    warn(7);
    both(8);
    rows(1500);
    long_line(100_000);
    wide_text(3);
    println!("split characters failed: {}", split_character(2));
    print!("left open by the program, ");
    open(9);
}
