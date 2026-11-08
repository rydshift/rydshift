//! Mutable borrows across an island's boundary. What the function changes through one is
//! changed for whoever lent it, whether the call returns or panics.

/// Reads through a raw pointer, which sets the function around it aside.
macro_rules! set_aside {
    () => {
        let value = 0_u8;
        let pointer = &value as *const u8;
        let _ = unsafe { pointer.read() };
    };
}

#[derive(Debug, Clone)]
struct Point {
    x: i32,
    y: i32,
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Direction {
    North,
    East,
    South,
    West,
}

#[derive(Debug)]
enum Shape {
    Empty,
    Circle(f64),
    Label(String),
}

#[derive(Debug)]
struct Counter {
    count: u32,
    history: Vec<u32>,
}

impl Counter {
    fn advance(&mut self, by: u32) -> u32 {
        set_aside!();
        self.history.push(self.count);
        self.count += by;
        self.count
    }
}

fn bump(count: &mut u32) {
    set_aside!();
    *count += 1;
}

fn append(text: &mut String, suffix: &str) -> u32 {
    set_aside!();
    text.push_str(suffix);
    text.len() as u32
}

fn push(numbers: &mut Vec<u8>, value: u8) {
    set_aside!();
    numbers.push(value);
}

fn emptied(words: &mut Vec<String>) -> u32 {
    set_aside!();
    let count = words.len() as u32;
    words.clear();
    count
}

fn reverse(numbers: &mut [u16]) {
    set_aside!();
    numbers.reverse();
}

fn swap(left: &mut i64, right: &mut i64) {
    set_aside!();
    std::mem::swap(left, right);
}

fn shift(point: &mut Point, by: i32) {
    set_aside!();
    point.x += by;
    point.y -= by;
}

fn turn(direction: &mut Direction) {
    set_aside!();
    *direction = match direction {
        Direction::North => Direction::East,
        Direction::East => Direction::South,
        Direction::South => Direction::West,
        Direction::West => Direction::North,
    };
}

fn grow(shape: &mut Shape) {
    set_aside!();
    *shape = match shape {
        Shape::Empty => Shape::Circle(1.0),
        Shape::Circle(radius) => Shape::Label(format!("a circle of {radius}")),
        Shape::Label(text) => Shape::Circle(text.len() as f64),
    };
}

fn taken(slot: &mut Option<String>) -> Option<String> {
    set_aside!();
    slot.take()
}

fn settled(outcome: &mut Result<u8, String>) {
    set_aside!();
    *outcome = match outcome {
        Ok(value) => Err(format!("was {value}")),
        Err(_) => Ok(0),
    };
}

fn rotate(values: &mut [u8; 4]) {
    set_aside!();
    values.rotate_left(1);
}

fn relabel(pair: &mut (u8, String)) {
    set_aside!();
    pair.0 += 1;
    pair.1 = pair.1.to_uppercase();
}

fn longest(words: &mut [String]) -> &str {
    set_aside!();
    words.sort_by_key(String::len);
    words.last().map_or("", String::as_str)
}

fn push_then_fail(numbers: &mut Vec<u8>, value: u8) {
    set_aside!();
    numbers.push(value);
    assert!(value < 100, "the value {value} is too large");
}

/// Says what it holds when it is dropped.
struct Holder {
    numbers: Vec<u8>,
}

impl Drop for Holder {
    fn drop(&mut self) {
        println!("dropped holding {:?}", self.numbers);
    }
}

pub fn main() {
    let mut count = 41;
    bump(&mut count);
    println!("bump: {count}");
    let mut text = String::from("caf");
    let length = append(&mut text, "\u{e9}");
    println!("append: {length} {text:?}");
    let mut numbers = vec![1, 2];
    push(&mut numbers, 3);
    push(&mut numbers, 4);
    println!("push: {numbers:?}");
    let mut words = vec![
        String::from("one"),
        String::from("three"),
        String::from("of"),
    ];
    let found = longest(&mut words).to_owned();
    println!("longest: {found:?} then {words:?}");
    let count = emptied(&mut words);
    println!("emptied: {count} {words:?}");
    let mut shorts = [1_u16, 2, 3, 4, 5];
    reverse(&mut shorts);
    println!("reverse: {shorts:?}");
    reverse(&mut shorts[1..4]);
    println!("reverse a part: {shorts:?}");
    let mut list = vec![10_u16, 20, 30];
    reverse(&mut list);
    println!("reverse a vector: {list:?}");
    let (mut left, mut right) = (i64::MIN, i64::MAX);
    swap(&mut left, &mut right);
    println!("swap: {left} {right}");
    let mut point = Point { x: 1, y: 1 };
    shift(&mut point, 5);
    println!("shift: {point:?}");
    bump_field(&mut point);
    println!("a field: {point:?}");
    let mut counts = [7_u32, 8, 9];
    bump(&mut counts[1]);
    println!("an element: {counts:?}");
    let mut direction = Direction::West;
    turn(&mut direction);
    println!("turn: {:?} {}", direction, direction == Direction::North);
    let mut shape = Shape::Empty;
    for _ in 0..3 {
        grow(&mut shape);
        println!("grow: {shape:?}");
    }
    let mut slot = Some(String::from("held"));
    let first = taken(&mut slot);
    let second = taken(&mut slot);
    println!("taken: {first:?} {second:?} {slot:?}");
    let mut outcome: Result<u8, String> = Ok(7);
    settled(&mut outcome);
    println!("settled: {outcome:?}");
    settled(&mut outcome);
    println!("settled again: {outcome:?}");
    let mut values = [1, 2, 3, 4];
    rotate(&mut values);
    println!("rotate: {values:?}");
    let mut pair = (9, String::from("nine"));
    relabel(&mut pair);
    println!("relabel: {pair:?}");
    let mut counter = Counter {
        count: 0,
        history: Vec::new(),
    };
    let first = counter.advance(2);
    let second = counter.advance(5);
    println!("advance: {first} {second}");
    println!("counter: {counter:?}");
}

/// Translated, and lends the island a field of what it borrows itself.
fn bump_field(point: &mut Point) {
    let mut y = point.y as u32;
    bump(&mut y);
    point.y = y as i32;
    let mut x = point.x as u32;
    bump(&mut x);
    point.x = x as i32;
}

pub fn panic_case_what_was_changed_before_a_panic_stays_changed() {
    let mut holder = Holder { numbers: vec![1] };
    push_then_fail(&mut holder.numbers, 2);
    println!("after the first: {:?}", holder.numbers);
    push_then_fail(&mut holder.numbers, 200);
    println!("never printed");
}
