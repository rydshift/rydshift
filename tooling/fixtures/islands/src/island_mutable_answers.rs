//! Mutable references an island function gives back into what it was lent to change: the program
//! changes its own value through each, in place, as Rust changes the one the reference refers to.

use std::collections::{BTreeMap, HashMap, VecDeque};

/// Reads through a raw pointer, which sets the function around it aside.
macro_rules! set_aside {
    () => {
        let value = 0_u8;
        let pointer = &value as *const u8;
        let _ = unsafe { pointer.read() };
    };
}

#[derive(Debug)]
struct Point {
    x: i32,
    y: i32,
}

#[derive(Debug)]
#[expect(
    dead_code,
    reason = "the fixture reads each field by printing the shape"
)]
enum Shape {
    Empty,
    Circle(f64),
    Rectangle { width: f64, height: f64 },
}

#[expect(
    clippy::ptr_arg,
    reason = "the island function takes the owned buffer by mutable reference, which is what crosses"
)]
fn slot(values: &mut Vec<u32>, index: usize) -> &mut u32 {
    set_aside!();
    &mut values[index]
}

fn last(values: &mut [u32]) -> Option<&mut u32> {
    set_aside!();
    values.last_mut()
}

#[expect(
    clippy::ptr_arg,
    reason = "the island function takes the owned buffer by mutable reference, which is what crosses"
)]
fn middle(values: &mut Vec<u32>) -> &mut [u32] {
    set_aside!();
    let end = values.len() - 1;
    &mut values[1..end]
}

#[expect(
    clippy::ptr_arg,
    reason = "the island function takes the owned buffer by mutable reference, which is what crosses"
)]
fn nothing(values: &mut Vec<u32>) -> &mut [u32] {
    set_aside!();
    &mut values[0..0]
}

fn whole(count: &mut u64) -> &mut u64 {
    set_aside!();
    count
}

fn field(point: &mut Point) -> &mut i32 {
    set_aside!();
    &mut point.y
}

#[expect(
    clippy::ptr_arg,
    reason = "the island function takes the owned buffer by mutable reference, which is what crosses"
)]
fn element(points: &mut Vec<Point>, index: usize) -> &mut Point {
    set_aside!();
    &mut points[index]
}

fn inner(points: &mut [Point]) -> &mut i32 {
    set_aside!();
    &mut points[1].x
}

fn width(shape: &mut Shape) -> Option<&mut f64> {
    set_aside!();
    match shape {
        Shape::Rectangle { width, .. } => Some(width),
        Shape::Circle(radius) => Some(radius),
        Shape::Empty => None,
    }
}

#[expect(
    clippy::ptr_arg,
    reason = "the island function takes the owned buffer by mutable reference, which is what crosses"
)]
fn tail(text: &mut String) -> &mut str {
    set_aside!();
    let start = text.len() - 3;
    &mut text[start..]
}

fn second(pair: &mut (u8, String)) -> &mut String {
    set_aside!();
    &mut pair.1
}

fn boxed(held: &mut Box<u16>) -> &mut u16 {
    set_aside!();
    held
}

fn counted<'map>(counts: &'map mut HashMap<String, u32>, key: &str) -> Option<&'map mut u32> {
    set_aside!();
    counts.get_mut(key)
}

fn ordered(scores: &mut BTreeMap<u8, Vec<u8>>, key: u8) -> Option<&mut Vec<u8>> {
    set_aside!();
    scores.get_mut(&key)
}

fn queued(queue: &mut VecDeque<i8>, index: usize) -> Option<&mut i8> {
    set_aside!();
    queue.get_mut(index)
}

#[expect(
    clippy::ptr_arg,
    reason = "the island function takes the owned buffer by mutable reference, which is what crosses"
)]
fn chosen<'second>(first: &mut Vec<u8>, second: &'second mut Vec<u8>) -> &'second mut u8 {
    set_aside!();
    first.push(0);
    &mut second[0]
}

#[expect(
    clippy::ptr_arg,
    reason = "the island function takes the owned buffer by mutable reference, which is what crosses"
)]
fn split(values: &mut Vec<u32>) -> (&mut u32, &mut [u32]) {
    set_aside!();
    let (head, rest) = values.split_at_mut(1);
    (&mut head[0], rest)
}

pub fn main() {
    let mut values = vec![1, 2, 3, 4, 5];
    *slot(&mut values, 2) += 30;
    println!("slot: {values:?}");
    if let Some(found) = last(&mut values) {
        *found = 50;
    }
    println!("last: {values:?}");
    for value in middle(&mut values).iter_mut() {
        *value *= 10;
    }
    println!("middle: {values:?}");
    let empty = nothing(&mut values);
    println!("nothing: {} {empty:?}", empty.len());
    let mut count = 7;
    *whole(&mut count) += 1;
    println!("whole: {count}");
    let mut point = Point { x: 1, y: 2 };
    *field(&mut point) = -2;
    println!("field: {point:?}");
    let mut points = vec![Point { x: 1, y: 1 }, Point { x: 2, y: 2 }];
    element(&mut points, 0).x = 100;
    *inner(&mut points) = 200;
    println!("points: {points:?}");
    for mut shape in [
        Shape::Empty,
        Shape::Circle(1.5),
        Shape::Rectangle {
            width: 2.0,
            height: 3.0,
        },
    ] {
        if let Some(found) = width(&mut shape) {
            *found *= 2.0;
        }
        println!("shape: {shape:?}");
    }
    let mut text = String::from("hello abc");
    tail(&mut text).make_ascii_uppercase();
    println!("tail: {text}");
    let mut pair = (1, String::from("one"));
    second(&mut pair).push_str(" and more");
    println!("second: {pair:?}");
    let mut held = Box::new(9_u16);
    *boxed(&mut held) += 1;
    println!("boxed: {held}");
    let mut counts = HashMap::from([(String::from("a"), 1), (String::from("b"), 2)]);
    if let Some(found) = counted(&mut counts, "b") {
        *found += 40;
    }
    println!("counted: {:?} {:?}", counts.get("a"), counts.get("b"));
    let mut scores = BTreeMap::from([(1, vec![1]), (2, vec![2])]);
    if let Some(found) = ordered(&mut scores, 2) {
        found.push(22);
    }
    println!("ordered: {scores:?}");
    let mut queue = VecDeque::from([1, 2, 3]);
    queue.push_front(0);
    if let Some(found) = queued(&mut queue, 3) {
        *found = -3;
    }
    println!("queued: {queue:?}");
    let mut first = vec![1];
    let mut others = vec![5, 6];
    *chosen(&mut first, &mut others) = 55;
    println!("chosen: {first:?} {others:?}");
    let (head, rest) = split(&mut values);
    *head = 0;
    rest.reverse();
    println!("split: {values:?}");
}
