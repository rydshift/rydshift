//! Covers: fixtures_addresses::mutable_addresses.
//! The addresses of mutable references to values held by value: a mutable borrow lies where the
//! place it borrows does, which a shared borrow of the place, a reborrow handed to a function and
//! a pointer made of it share, a field past its struct's start by its offset and an element of an
//! array past the first by its index times its size. A pointer to a slice lies where its first
//! element does, and two are equal where they start there and are as long. No address is printed.

struct Point {
    x: i32,
    y: i32,
}

/// Where the place `value` borrows lies, after it is written through.
fn bumped(value: &mut u32) -> String {
    *value += 1;
    format!("{value:p}")
}

pub fn main() {
    let mut count = 1u32;
    let shared = format!("{:p}", &count);
    let through = bumped(&mut count);
    let borrowed = &mut count;
    let mutable = format!("{borrowed:p}");
    let pointer = std::ptr::from_mut(borrowed);
    println!(
        "same {} {} {} {count}",
        shared == through,
        shared == mutable,
        pointer.addr() == (&raw const count).addr()
    );
    let mut point = Point { x: 1, y: 2 };
    let x = format!("{:p}", &mut point.x);
    let y = (&raw mut point.y).addr();
    let start = (&raw const point).addr();
    println!(
        "fields {} {} {}",
        x == format!("{:p}", &raw const point.x),
        y.abs_diff((&raw mut point.x).addr()),
        start <= y,
    );
    point.x += point.y;
    let mut values = [10u32, 20, 30];
    let second = format!("{:p}", &mut values[1]);
    let third = (&raw mut values[2]).addr();
    println!(
        "elements {} {} {}",
        second == format!("{:p}", &values[1]),
        third.abs_diff((&raw const values[0]).addr()),
        point.x
    );
    let slice: &mut [u32] = &mut values;
    let pointer: *mut [u32] = &raw mut *slice;
    let tail: *const [u32] = &slice[1..];
    println!(
        "slices {} {} {} {}",
        std::ptr::eq(pointer, pointer.cast_const()),
        std::ptr::eq(pointer, tail),
        pointer.addr().abs_diff(tail.addr()),
        std::ptr::addr_eq(pointer, tail)
    );
}
