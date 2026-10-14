//! Items of the library that the package's binaries reach into, as `binary_uses_library` does.

use std::fmt;
use std::sync::Mutex;

pub const LIMIT: u32 = 3;

pub static GREETINGS: [&str; 2] = ["hello", "goodbye"];

#[derive(Debug, Clone, PartialEq)]
pub struct Point {
    pub x: i32,
    pub y: i32,
}

impl Point {
    pub fn new(x: i32, y: i32) -> Self {
        Point { x, y }
    }

    pub fn manhattan(&self) -> i32 {
        self.x.abs() + self.y.abs()
    }
}

impl fmt::Display for Point {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "({}, {})", self.x, self.y)
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Shape {
    Circle { radius: u32 },
    Square(u32),
    Empty,
}

pub trait Area {
    fn area(&self) -> u32;

    fn describe(&self) -> String {
        format!("an area of {}", self.area())
    }
}

impl Area for Shape {
    fn area(&self) -> u32 {
        match self {
            Shape::Circle { radius } => 3 * radius * radius,
            Shape::Square(side) => side * side,
            Shape::Empty => 0,
        }
    }
}

pub fn total_area<T: Area>(items: &[T]) -> u32 {
    items.iter().map(Area::area).sum()
}

pub struct Logger {
    pub name: String,
}

impl Drop for Logger {
    fn drop(&mut self) {
        println!("logger {} closed", self.name);
    }
}

pub fn open(name: &str) -> Logger {
    println!("logger {name} opened");
    Logger {
        name: name.to_string(),
    }
}

pub fn clamp_to_limit(value: u32) -> u32 {
    value.min(LIMIT)
}

pub static VISITS: Mutex<u32> = Mutex::new(0);

pub fn visit() -> u32 {
    let mut visits = VISITS
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    *visits += 1;
    *visits
}

pub trait Producer {
    type Output;

    fn produce(&self) -> Self::Output;
}

pub fn produce_all<T: Producer>(items: &[T]) -> Vec<T::Output> {
    items.iter().map(Producer::produce).collect()
}

pub fn apply_twice<F: Fn(u32) -> u32>(function: F, value: u32) -> u32 {
    function(function(value))
}

pub struct Countdown {
    pub from: u32,
}

impl Iterator for Countdown {
    type Item = u32;

    fn next(&mut self) -> Option<u32> {
        if self.from == 0 {
            None
        } else {
            self.from -= 1;
            Some(self.from)
        }
    }
}

pub fn main() {
    let point = Point::new(3, -4);
    println!("{point} is {} away", point.manhattan());
    println!(
        "{}",
        total_area(&[Shape::Square(2), Shape::Circle { radius: 1 }])
    );
    let _logger = open("library");
    println!("{} {}", clamp_to_limit(9), GREETINGS[0]);
    println!("visit {}", visit());
    println!("{}", apply_twice(|value| value * 3, 2));
    println!("{:?}", Countdown { from: 3 }.collect::<Vec<_>>());
}
