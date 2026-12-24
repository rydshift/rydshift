//! Boxes that cross to an island in a program that reads where a box's value lies: taken, given back,
//! in a struct, a vector and an option, and lent to change, each read as its value on both sides.

use std::ptr;

/// Reads through a raw pointer, which sets the function around it aside.
macro_rules! set_aside {
    () => {
        let value = 0_u8;
        let pointer = &raw const value;
        // SAFETY: `pointer` was made from `value`, which is alive.
        let _read = unsafe { pointer.read() };
    };
}

/// A box of a number, and one of a struct, which the program reads the addresses of.
#[derive(Debug, Clone, PartialEq)]
pub struct Held {
    pub number: Box<u32>,
    pub point: Box<Point>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Point {
    pub x: i32,
    pub y: i32,
}

/// Generic code that reads where a box's value lies, so every box of its instances is held alike.
fn lies<Value>(boxed: &Value) -> usize {
    ptr::from_ref(boxed).addr()
}

fn moved<Value>(boxed: Box<Value>) -> (bool, Box<Value>) {
    let before = lies(&*boxed);
    let after = boxed;
    (lies(&*after) == before, after)
}

pub fn doubled(number: Box<u32>) -> Box<u32> {
    set_aside!();
    Box::new(number.wrapping_mul(2))
}

pub fn summed(held: &Held) -> i64 {
    set_aside!();
    i64::from(*held.number) + i64::from(held.point.x) + i64::from(held.point.y)
}

pub fn made(numbers: Vec<Box<u32>>) -> Option<Held> {
    set_aside!();
    let number = numbers.into_iter().next()?;
    Some(Held {
        point: Box::new(Point { x: 3, y: 4 }),
        number,
    })
}

pub fn raised(number: &mut Box<u32>) {
    set_aside!();
    **number = number.wrapping_add(1);
}

pub fn main() {
    let (same, number) = moved(doubled(Box::new(21)));
    println!("doubled {same} {number}");
    let (same, point) = moved(Box::new(Point { x: 1, y: 2 }));
    println!("point {same} {point:?}");
    let held = Held { number, point };
    println!("summed {}", summed(&held));
    let copied = held.clone();
    println!(
        "copied {} {}",
        copied == held,
        lies(&*copied.number) == lies(&*held.number)
    );
    let Some(made) = made(vec![Box::new(5), Box::new(6)]) else {
        println!("made none");
        return;
    };
    println!("made {made:?}");
    let (same, mut number) = moved(made.number);
    raised(&mut number);
    println!("raised {same} {number}");
}
