//! Covers: fixtures_addresses::dangling_elements.
//! A vector that allocated nothing points at the alignment of its element, as Rust's dangling
//! buffer does, and so does one of elements of no size however many it holds; a vector emptied
//! keeps its buffer, and one grown leaves the dangling address.

use std::mem::align_of;
use std::ptr;

struct Reading {
    level: i32,
}

struct Marker;

pub fn main() {
    let readings: Vec<Reading> = Vec::with_capacity(0);
    let markers: Vec<Marker> = (0..3).map(|_| Marker).collect();
    println!(
        "empty {} {} {}",
        readings.as_ptr().addr(),
        markers.as_ptr().addr(),
        markers.len()
    );
    let mut held = vec![Reading { level: 4 }];
    let before = held.as_ptr();
    // SAFETY: `before` points at the vector's one element, which is alive.
    let level = unsafe { (*before).level };
    held.clear();
    println!(
        "cleared {} {} {level}",
        ptr::eq(held.as_ptr(), before),
        held.as_ptr().addr() == align_of::<Reading>()
    );
    let mut grown: Vec<Reading> = Vec::new();
    let dangling = grown.as_ptr().addr();
    grown.push(Reading { level: 3 });
    // SAFETY: the vector holds one element, which `as_ptr` points at.
    let level = unsafe { (*grown.as_ptr()).level };
    println!(
        "grown {dangling} {} {level}",
        grown.as_ptr().addr() == dangling
    );
}
