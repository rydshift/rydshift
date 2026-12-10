//! Covers: fixtures::bin::binary_null_reference.
//! A null raw pointer made a reference, which a program built with Rust's checks of undefined
//! behavior refuses even where nothing is read: the check reports where the reference is made,
//! and the process aborts, as the panic cannot unwind.

use std::hint::black_box;
use std::ptr;

#[derive(Clone, Copy)]
struct Marker;

fn main() {
    let none: *const Marker = black_box(ptr::null());
    // SAFETY: a read of a zero-sized value reads nothing, which even a null pointer may do.
    let _read: Marker = unsafe { *none };
    println!("read nothing");
    // SAFETY: none: the reference is of a null pointer, which the checks refuse.
    let reference: &Marker = unsafe { &*none };
    println!("never {}", ptr::eq(reference, reference));
}
