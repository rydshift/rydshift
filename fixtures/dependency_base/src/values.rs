//! Values a dependent uses through the traits they implement: derived traits, an operator, a
//! conversion and an iterator; and a closure and a function value made in generic code, which a
//! dependent may send to a worker.

use std::ops::Add;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Point {
    pub x: i32,
    pub y: i32,
}

impl Add for Point {
    type Output = Point;

    fn add(self, other: Point) -> Point {
        Point {
            x: self.x + other.x,
            y: self.y + other.y,
        }
    }
}

impl From<(i32, i32)> for Point {
    fn from((x, y): (i32, i32)) -> Point {
        Point { x, y }
    }
}

/// Counts down from its value to one.
pub struct Countdown(pub u8);

impl Iterator for Countdown {
    type Item = u8;

    fn next(&mut self) -> Option<u8> {
        let current = self.0;
        self.0 = current.checked_sub(1)?;
        Some(current)
    }
}

/// A closure made in this crate's generic code, which a crate that links it may send to a
/// worker: it adds what it captured.
pub fn offsetting<T: Into<u32> + Copy + 'static>(offset: T) -> impl Fn(u32) -> u32 + 'static {
    move |value| value.saturating_add(offset.into())
}

/// What this crate's generic code makes a function value of.
fn squared<T: Copy + core::ops::Mul<Output = T>>(value: T) -> T {
    value * value
}

/// A function value made in this crate's generic code, of the type it is chosen at.
pub fn squaring<T: Copy + core::ops::Mul<Output = T>>() -> fn(T) -> T {
    squared::<T>
}
