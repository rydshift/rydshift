//! Methods with bounds of their own inside items with bounds: a trait's provided methods, one
//! of them bounded by the trait itself, whose record then holds a method handed a record of the
//! same trait, and the methods of an impl with bounds.

use std::fmt::Display;

trait Shape: Clone {
    fn area(&self) -> u32;
    fn name(&self) -> String;

    fn compare<Other: Shape>(&self, other: &Other) -> String {
        let order = if self.area() >= other.area() {
            ">="
        } else {
            "<"
        };
        format!("{} {order} {}", self.name(), other.name())
    }

    fn twice<Other: Shape>(&self, other: &Other) -> String {
        format!("{} / {}", other.compare(self), self.compare(other))
    }
}

#[derive(Clone)]
struct Square(u32);

#[derive(Clone)]
struct Rectangle(u32, u32);

impl Shape for Square {
    fn area(&self) -> u32 {
        self.0 * self.0
    }

    fn name(&self) -> String {
        format!("square {}", self.0)
    }
}

impl Shape for Rectangle {
    fn area(&self) -> u32 {
        self.0 * self.1
    }

    fn name(&self) -> String {
        format!("rectangle {}x{}", self.0, self.1)
    }
}

struct Labelled<T>(T);

impl<T: Display> Labelled<T> {
    fn with<Other: Display>(&self, other: &Other) -> String {
        format!("{}: {other}", self.0)
    }
}

fn describe<First: Shape, Second: Shape>(first: &First, second: &Second) -> String {
    first.twice(second)
}

pub fn main() {
    println!("{}", Square(3).compare(&Rectangle(2, 4)));
    println!("{}", describe(&Rectangle(1, 1), &Square(2)));
    println!("{}", describe(&Square(5), &Square(5)));
    println!("{}", Labelled("area").with(&Square(4).area()));
}
