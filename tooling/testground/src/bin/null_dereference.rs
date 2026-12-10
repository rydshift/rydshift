//! Covers: fixtures::bin::binary_null_dereference.
//! A raw pointer read while it is null, which a program built with Rust's checks of undefined
//! behavior refuses: the check reports where the read is, and the process aborts, as the panic
//! cannot unwind.

use std::hint::black_box;
use std::ptr;

struct Point {
    x: i32,
}

fn main() {
    let point = Point { x: 3 };
    let at: *const Point = black_box(&raw const point);
    // SAFETY: `at` points at `point`, which lives to the end of `main`.
    println!("read {}", unsafe { (*at).x });
    let none: *const Point = black_box(ptr::null());
    // SAFETY: none: the read is of a null pointer, which the checks refuse before it happens.
    println!("never {}", unsafe { (*none).x });
}
