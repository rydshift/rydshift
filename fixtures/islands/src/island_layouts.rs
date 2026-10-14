//! Layout queries in island functions. An island is compiled for a target of its own, and a
//! query in it is answered there: the build goes through only where that is the answer the
//! crate was analysed with, which it is for every type here.

use std::alloc::Layout;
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
        1 => size_of::<u16>(),
        2 => size_of::<u32>(),
        3 => size_of::<u64>(),
        4 => size_of::<i128>(),
        5 => size_of::<f32>(),
        6 => size_of::<f64>(),
        7 => size_of::<bool>(),
        8 => size_of::<char>(),
        9 => size_of::<()>(),
        10 => size_of::<[u16; 7]>(),
        11 => size_of::<(u8, u32)>(),
        12 => size_of::<(u64, u8)>(),
        13 => size_of::<Record>(),
        14 => size_of::<Reordered>(),
        15 => size_of::<Nested>(),
        16 => size_of::<Shape>(),
        17 => size_of::<Option<u32>>(),
        18 => size_of::<Option<bool>>(),
        19 => size_of::<Option<char>>(),
        20 => size_of::<Option<NonZeroU32>>(),
        21 => size_of::<[Record; 3]>(),
        _ => 0,
    };
    bytes as u32
}

fn alignment(kind: u8) -> u32 {
    let bytes = match kind {
        0 => align_of::<u8>(),
        1 => align_of::<u16>(),
        2 => align_of::<u32>(),
        3 => align_of::<u64>(),
        4 => align_of::<i128>(),
        5 => align_of::<f32>(),
        6 => align_of::<f64>(),
        7 => align_of::<Record>(),
        8 => align_of::<Reordered>(),
        9 => align_of::<Shape>(),
        10 => align_of::<[u16; 7]>(),
        11 => align_of::<Option<u64>>(),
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
    let shapes = [
        Shape::Empty,
        Shape::Circle(1.5),
        Shape::Rectangle {
            width: 2.0,
            height: 4.0,
        },
    ];
    let mut area = 0.0;
    for shape in &shapes {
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

pub fn main() {
    for kind in 0..23 {
        println!("size {}: {}", kind, size(kind));
    }
    for kind in 0..13 {
        println!("alignment {}: {}", kind, alignment(kind));
    }
    for index in 0..8 {
        println!("field {}: {}", index, field(index));
    }
    println!(
        "values: {} {} {}",
        of_values(0),
        of_values(4),
        of_values(200)
    );
    println!("layouts: {} {}", as_a_layout(0), as_a_layout(5));
    println!("held: {}", held());
}
