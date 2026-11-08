//! Covers: fixtures::bin::binary_uses_library, fixtures::bin::binary_unit.
//! A binary whose `main` returns nothing reaches into the library of its package: its functions,
//! generic ones with the binary's own types, its types, their methods and trait impls, its
//! constants and statics, and the drop glue of its types.

use testground::library::{
    Area, Countdown, GREETINGS, LIMIT, Point, Producer, Shape, VISITS, apply_twice, clamp_to_limit,
    open, produce_all, total_area, visit,
};

struct Plot {
    width: u32,
    depth: u32,
}

impl Area for Plot {
    fn area(&self) -> u32 {
        self.width * self.depth
    }
}

struct Word(&'static str);

impl Producer for Word {
    type Output = usize;

    fn produce(&self) -> usize {
        self.0.len()
    }
}

fn main() {
    let point = Point::new(-2, 5);
    let copy = point.clone();
    println!("{point} {copy:?} {} {}", point == copy, point.manhattan());
    let shapes = [Shape::Square(3), Shape::Circle { radius: 2 }, Shape::Empty];
    for shape in shapes {
        match shape {
            Shape::Circle { radius } => println!("circle of {radius}: {}", shape.describe()),
            Shape::Square(side) => println!("square of {side}: {}", shape.area()),
            Shape::Empty => println!("empty: {shape:?}"),
        }
    }
    let plots = [Plot { width: 2, depth: 3 }, Plot { width: 4, depth: 1 }];
    println!(
        "{} {} {}",
        total_area(&shapes),
        total_area(&plots),
        plots[0].describe()
    );
    println!(
        "limit {LIMIT} clamped {} {}",
        clamp_to_limit(10),
        GREETINGS[1]
    );
    let offset = 5;
    println!(
        "{:?} {}",
        produce_all(&[Word("one"), Word("three")]),
        apply_twice(|value| value + offset, 1)
    );
    for left in (Countdown { from: 3 }) {
        println!("countdown {left}");
    }
    println!("visits {} {}", visit(), visit());
    if let Ok(mut visits) = VISITS.lock() {
        *visits += 10;
    }
    println!("visits after the binary's {}", visit());
    let logger = open("binary");
    println!("logging to {}", logger.name);
    drop(logger);
    let _kept = open("kept");
    println!("end of main");
}
