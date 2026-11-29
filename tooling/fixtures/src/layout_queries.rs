//! Memory-layout queries use rustc's concrete answers and handed generic layouts.

use std::alloc::Layout;

pub trait Marker {
    fn marker(&self) -> u8;
}

impl Marker for u64 {
    fn marker(&self) -> u8 {
        7
    }
}

#[repr(C)]
pub struct Record {
    pub byte: u8,
    pub word: u32,
    pub tail: u16,
}

#[repr(C)]
pub struct GenericRecord<T> {
    pub byte: u8,
    pub value: T,
}

pub enum Choice {
    Empty,
    Byte(u8),
    Word(u32),
}

fn generic<T>(value: &T) -> (usize, usize, usize, usize) {
    (
        std::mem::size_of::<T>(),
        std::mem::align_of::<T>(),
        std::mem::size_of_val(value),
        std::mem::align_of_val(value),
    )
}

fn dynamic(value: &dyn Marker) -> (usize, usize) {
    (std::mem::size_of_val(value), std::mem::align_of_val(value))
}

fn generic_offset<T>() -> usize {
    std::mem::offset_of!(GenericRecord<T>, value)
}

fn through_nested_function() -> usize {
    fn inner() -> usize {
        std::mem::align_of::<u64>()
    }
    inner()
}

struct Meter;

impl Meter {
    fn through_method(&self) -> usize {
        fn inner() -> usize {
            std::mem::size_of::<u32>()
        }
        inner()
    }
}

pub fn main() {
    let through_closure = || std::mem::align_of::<u16>();
    println!(
        "record: {} {}",
        std::mem::size_of::<Record>(),
        std::mem::align_of::<Record>()
    );
    println!(
        "offsets: {} {}",
        std::mem::offset_of!(Record, word),
        std::mem::offset_of!(Record, tail)
    );
    println!(
        "enum: {} {}",
        std::mem::size_of::<Choice>(),
        std::mem::align_of::<Choice>()
    );
    println!("tuple: {:?}", generic(&(1_u8, 2_u32, 3_u16)));
    println!("array: {:?}", generic(&[1_u16, 2, 3, 4, 5]));
    println!("niche: {:?}", generic(&Some(&9_u8)));
    println!(
        "generic offsets: {} {}",
        generic_offset::<u16>(),
        generic_offset::<u64>()
    );
    let layout = Layout::new::<Option<&u8>>();
    println!("layout: {} {}", layout.size(), layout.align());
    println!("dyn: {:?}", dynamic(&7_u64));
    println!(
        "nested: {} {} {}",
        through_nested_function(),
        through_closure(),
        Meter.through_method()
    );
}
