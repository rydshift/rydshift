//! `as_ptr` of a vector that allocated nothing lies at the alignment of its element, as Rust's
//! dangling buffer does, and so does that of elements of no size however many it holds; a vector
//! emptied keeps where its buffer is. Those alignments are the addresses printed; of the rest only
//! what must hold of them.

use std::mem::align_of;
use std::ptr;

struct Reading {
    level: i32,
}

struct Total {
    sum: u64,
}

struct Marker;

fn first_address(readings: &[Reading]) -> usize {
    readings.as_ptr().addr()
}

pub fn main() {
    let readings: Vec<Reading> = Vec::new();
    let totals: Vec<Total> = Vec::with_capacity(0);
    println!(
        "empty {} {} {}",
        readings.as_ptr().addr(),
        totals.as_ptr().addr(),
        first_address(&readings)
    );
    let markers: Vec<Marker> = (0..3).map(|_| Marker).collect();
    println!("markers {} {}", markers.as_ptr().addr(), markers.len());
    let mut held = vec![Reading { level: 4 }];
    let before = held.as_ptr();
    // SAFETY: `before` points at the vector's one element, which is alive.
    let level = unsafe { (*before).level };
    held.clear();
    println!(
        "cleared {} {} {} {level}",
        ptr::eq(held.as_ptr(), before),
        held.as_ptr().addr() == align_of::<Reading>(),
        held.capacity()
    );
    let mut grown: Vec<Total> = Vec::new();
    let dangling = grown.as_ptr().addr();
    grown.push(Total { sum: 3 });
    // SAFETY: the vector holds one element, which `as_ptr` points at.
    let sum = unsafe { (*grown.as_ptr()).sum };
    println!(
        "grown {dangling} {} {sum}",
        grown.as_ptr().addr() == dangling
    );
}
