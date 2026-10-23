//! Discriminants: explicit, counted on from an explicit one, negative and of a `repr`, read by
//! `as` from a variable and compared by a derived ordering, which orders by them, and
//! `mem::discriminant` of an enum with and without fields.

use std::collections::HashSet;
use std::mem;

/// Variants that hold values, compared by their variant alone.
enum Shape {
    Circle(f64),
    Square { side: f64 },
    Point,
}

fn size(shape: &Shape) -> f64 {
    match shape {
        Shape::Circle(radius) => *radius,
        Shape::Square { side } => *side,
        Shape::Point => 0.0,
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Level {
    Low = 10,
    Middle = 2,
    High,
}

#[derive(Clone, Copy, Debug)]
#[repr(i8)]
enum Signed {
    Negative = -2,
    Next,
    Big = 127,
}

#[derive(Clone, Copy, Debug)]
#[repr(u64)]
enum Wide {
    Small = 1,
    Huge = u64::MAX,
}

#[derive(Clone, Copy)]
#[repr(u8)]
enum Byte {
    Top = 255,
}

fn number(level: Level) -> i32 {
    level as i32
}

pub fn main() {
    let levels = [Level::Low, Level::Middle, Level::High];
    for level in levels {
        println!(
            "{level:?} {} {} {}",
            level as i32,
            level as u8,
            number(level)
        );
    }
    let mut sorted = levels;
    sorted.sort();
    println!("{sorted:?}");
    println!(
        "{} {:?}",
        Level::Low > Level::High,
        Level::Middle.cmp(&Level::High)
    );
    for signed in [Signed::Negative, Signed::Next, Signed::Big] {
        println!(
            "{signed:?} {} {} {}",
            signed as i8, signed as u8, signed as i64
        );
    }
    for wide in [Wide::Small, Wide::Huge] {
        println!("{wide:?} {} {} {}", wide as u64, wide as i64, wide as u8);
    }
    let byte = Byte::Top;
    println!("{} {}", byte as i8, byte as u16);
    let reference = &Level::High;
    println!("{}", *reference as usize);
    println!(
        "{} {}",
        mem::discriminant(&Level::Low) == mem::discriminant(&Level::Low),
        mem::discriminant(&Level::Low) == mem::discriminant(&Level::High)
    );
    let shapes = [
        Shape::Circle(1.0),
        Shape::Circle(2.5),
        Shape::Square { side: 3.0 },
        Shape::Point,
    ];
    let kinds: HashSet<mem::Discriminant<Shape>> = shapes.iter().map(mem::discriminant).collect();
    println!(
        "{} {} {} {:?}",
        kinds.len(),
        shapes.iter().map(size).sum::<f64>(),
        mem::discriminant(&shapes[0]) == mem::discriminant(&shapes[1]),
        mem::discriminant(&Level::Middle)
    );
}
