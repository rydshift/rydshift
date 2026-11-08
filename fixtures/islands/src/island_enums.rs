//! Enums of plain data across an island's boundary: one of names alone, and one whose
//! variants hold values, by position and by name.

/// Reads through a raw pointer, which sets the function around it aside.
macro_rules! set_aside {
    () => {
        let value = 0_u8;
        let pointer = &value as *const u8;
        let _ = unsafe { pointer.read() };
    };
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Direction {
    North,
    East,
    South,
    West,
}

#[derive(Debug, Clone, PartialEq)]
enum Shape {
    Empty,
    Circle(f64),
    Rectangle { width: f32, height: f32 },
    Label(String, Direction),
}

#[derive(Debug)]
enum Only {
    One { value: u8 },
}

#[derive(Debug)]
enum Level {
    Low = 10,
    High = 200,
}

#[derive(Debug)]
struct Sign {
    facing: Direction,
    shape: Shape,
    levels: Vec<Level>,
}

fn turned(direction: Direction) -> Direction {
    set_aside!();
    match direction {
        Direction::North => Direction::East,
        Direction::East => Direction::South,
        Direction::South => Direction::West,
        Direction::West => Direction::North,
    }
}

fn opposite(direction: &Direction) -> Direction {
    set_aside!();
    turned(turned(*direction))
}

fn heading(degrees: u16) -> Option<Direction> {
    set_aside!();
    match degrees {
        0 => Some(Direction::North),
        90 => Some(Direction::East),
        180 => Some(Direction::South),
        270 => Some(Direction::West),
        _ => None,
    }
}

fn area(shape: &Shape) -> f64 {
    set_aside!();
    match shape {
        Shape::Empty | Shape::Label(..) => 0.0,
        Shape::Circle(radius) => radius * radius * 3.0,
        Shape::Rectangle { width, height } => f64::from(width * height),
    }
}

fn scaled(shape: Shape, factor: f32) -> Shape {
    set_aside!();
    match shape {
        Shape::Empty => Shape::Empty,
        Shape::Circle(radius) => Shape::Circle(radius * f64::from(factor)),
        Shape::Rectangle { width, height } => Shape::Rectangle {
            width: width * factor,
            height: height * factor,
        },
        Shape::Label(text, direction) => Shape::Label(text.repeat(factor as usize), direction),
    }
}

fn every_shape() -> Vec<Shape> {
    set_aside!();
    vec![
        Shape::Empty,
        Shape::Circle(1.5),
        Shape::Rectangle {
            width: 2.0,
            height: 0.5,
        },
        Shape::Label(String::from("gr\u{fc}n"), Direction::West),
    ]
}

fn bumped(only: Only) -> Only {
    set_aside!();
    let Only::One { value } = only;
    Only::One { value: value + 1 }
}

fn raised(level: Level) -> Level {
    set_aside!();
    match level {
        Level::Low => Level::High,
        Level::High => Level::Low,
    }
}

fn number_of(level: &Level) -> u8 {
    set_aside!();
    match level {
        Level::Low => Level::Low as u8,
        Level::High => Level::High as u8,
    }
}

fn posted(facing: Direction, text: &str) -> Sign {
    set_aside!();
    Sign {
        facing,
        shape: Shape::Label(text.to_owned(), opposite(&facing)),
        levels: vec![Level::High, Level::Low, Level::High],
    }
}

fn read(sign: &Sign) -> String {
    set_aside!();
    format!("{:?} {:?} {:?}", sign.facing, sign.shape, sign.levels)
}

pub fn main() {
    for direction in [
        Direction::North,
        Direction::East,
        Direction::South,
        Direction::West,
    ] {
        println!(
            "{:?}: turned {:?} opposite {:?}",
            direction,
            turned(direction),
            opposite(&direction)
        );
    }
    println!(
        "heading: {:?} {:?} {:?}",
        heading(0),
        heading(270),
        heading(45)
    );
    for shape in every_shape() {
        let twice = scaled(shape.clone(), 2.0);
        println!("{:?}: area {} twice {:?}", shape, area(&shape), twice);
        match twice {
            Shape::Empty => println!("  nothing"),
            Shape::Circle(radius) => println!("  a circle of {radius}"),
            Shape::Rectangle { width, height } => println!("  {width} by {height}"),
            Shape::Label(text, direction) => println!("  {text} facing {direction:?}"),
        }
    }
    let Only::One { value } = bumped(Only::One { value: 41 });
    println!("only: {value}");
    let level = raised(Level::Low);
    println!("level: {:?} {}", level, number_of(&level));
    println!("and back: {:?}", raised(level));
    let sign = posted(Direction::East, "exit");
    println!("sign: {}", read(&sign));
    println!(
        "sign here: {:?} {:?} {:?}",
        sign.facing, sign.shape, sign.levels
    );
    println!(
        "same: {} {}",
        turned(Direction::West) == Direction::North,
        scaled(Shape::Circle(1.0), 3.0) == Shape::Circle(3.0)
    );
}

pub fn panic_case_overflow_in_a_variant() {
    bumped(Only::One { value: 255 });
}
