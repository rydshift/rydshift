//! A box given up by `Box::into_raw` and taken back by `Box::from_raw`: of a number, a struct, a
//! trait object, a slice, text, `()` and a closure, written through the pointer between, and of a
//! value generic code boxes, each read where it lies before and after.

use std::fmt::Debug;
use std::ptr;

#[derive(Debug)]
struct Point {
    x: i32,
    y: i32,
}

trait Shape: Debug {
    fn area(&self) -> i32;
}

impl Shape for Point {
    fn area(&self) -> i32 {
        self.x.wrapping_mul(self.y)
    }
}

impl Drop for Point {
    fn drop(&mut self) {
        println!("drop {} {}", self.x, self.y);
    }
}

/// A box generic code makes, given up as a raw pointer and taken back, read where it lies each way.
fn round<Held: Debug>(held: Held) -> (bool, Box<Held>) {
    let boxed = Box::new(held);
    let before = ptr::from_ref(&*boxed).addr();
    let raw = Box::into_raw(boxed);
    let same = raw.addr() == before;
    // SAFETY: `raw` is what `into_raw` gave, taken back once.
    let back = unsafe { Box::from_raw(raw) };
    (same && ptr::from_ref(&*back).addr() == before, back)
}

pub fn main() {
    let boxed = Box::new(7_u32);
    let before = ptr::from_ref(&*boxed).addr();
    let raw = Box::into_raw(boxed);
    // SAFETY: `raw` points at the box's value, which nothing else holds.
    unsafe { *raw = (*raw).wrapping_add(1) };
    // SAFETY: `raw` is what `into_raw` gave, taken back once.
    let back = unsafe { Box::from_raw(raw) };
    println!("number {} {back}", raw.addr() == before);
    let point = Box::new(Point { x: 2, y: 3 });
    let at = ptr::from_ref(&*point).addr();
    let raw = Box::into_raw(point);
    // SAFETY: `raw` points at the box's value, which nothing else holds.
    unsafe { (*raw).x = 5 };
    // SAFETY: `raw` is what `into_raw` gave, taken back once.
    let back = unsafe { Box::from_raw(raw) };
    println!(
        "point {} {} {back:?}",
        raw.addr() == at,
        ptr::from_ref(&*back).addr() == at
    );
    drop(back);
    let shape: Box<dyn Shape> = Box::new(Point { x: 4, y: 4 });
    let raw = Box::into_raw(shape);
    // SAFETY: `raw` is what `into_raw` gave, taken back once.
    let back = unsafe { Box::from_raw(raw) };
    println!("shape {}", back.area());
    let slice: Box<[u32]> = vec![1, 2, 3].into_boxed_slice();
    let first = slice.as_ptr().addr();
    let raw = Box::into_raw(slice);
    // SAFETY: `raw` is what `into_raw` gave, taken back once.
    let back = unsafe { Box::from_raw(raw) };
    println!("slice {} {back:?}", back.as_ptr().addr() == first);
    let text: Box<str> = Box::from("text");
    let raw = Box::into_raw(text);
    // SAFETY: `raw` is what `into_raw` gave, taken back once.
    let back = unsafe { Box::from_raw(raw) };
    println!("text {back}");
    let unit = Box::new(());
    let raw = Box::into_raw(unit);
    // SAFETY: `raw` is what `into_raw` gave, taken back once.
    let back = unsafe { Box::from_raw(raw) };
    println!(
        "unit {back:?} {}",
        raw.addr() == ptr::from_ref(&*back).addr()
    );
    let add = 3_i32;
    let call: Box<dyn Fn(i32) -> i32> = Box::new(move |value: i32| value.wrapping_add(add));
    let raw = Box::into_raw(call);
    // SAFETY: `raw` is what `into_raw` gave, taken back once.
    let back = unsafe { Box::from_raw(raw) };
    println!("closure {}", back(4));
    let (same, back) = round(Point { x: 1, y: 1 });
    println!("generic point {same} {back:?}");
    let (same, back) = round(3_u8);
    println!("generic number {same} {back}");
    let (same, back) = round(String::from("owned"));
    println!("generic string {same} {back}");
}
