//@ backend: swift
// Swift holds an integer and a struct by value, so a pointer to one is the place it is in, which
// has no address to write, compare or exchange by; and a pointer to an object of the runtime's
// is that object, which cannot follow a place the function gives a new value whole.

use std::sync::atomic::{AtomicPtr, Ordering};

pub struct Point {
    pub x: i32,
}

pub fn shown(value: &u8) -> String {
    format!("{value:p}")
    //~^ ERROR rydshift: this reads the address a raw pointer holds, and what it points at is a value Swift holds by value, which has no address
}

pub fn compared(first: &Point, second: &Point) -> bool {
    std::ptr::eq(first, second)
    //~^ ERROR rydshift: this reads the address a raw pointer holds, and what it points at is a value Swift holds by value, which has no address
}

pub fn exchanged(held: &AtomicPtr<i32>, current: *mut i32) -> bool {
    held.compare_exchange(current, std::ptr::null_mut(), Ordering::AcqRel, Ordering::Acquire)
        //~^ ERROR rydshift: this reads the address a raw pointer holds, and what it points at is a value Swift holds by value, which has no address
        .is_ok()
}

pub fn replaced() -> usize {
    let mut items = vec![1];
    let at = &raw const items;
    //~^ ERROR rydshift: a raw pointer to an object in a place this function gives a new value whole while the pointer may live, which Swift holds as the object the pointer was made of
    items = vec![2, 3];
    // SAFETY: `at` points at `items`, which is alive.
    unsafe { (*at).len() + items.len() }
}
