//! Covers: fixtures_islands::island_enums, fixtures_islands::island_structs.
//! A crate's types across an island's boundary: enums of names alone, with explicit
//! discriminants, and with variants holding values by position and by name; and structs by value
//! and borrowed, in and out, one inside another, a tuple struct, a unit struct and one declared
//! in a module with a field nothing outside can name; and a struct and an enum that hold
//! themselves, behind a box and in a vector.

use crate::aside::set_aside;

#[derive(Clone, Copy, Debug, PartialEq)]
enum Direction {
    North,
    East,
    South,
    West,
}

#[derive(Clone, Debug, PartialEq)]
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
    [
        Direction::North,
        Direction::East,
        Direction::South,
        Direction::West,
    ]
    .get(usize::from(degrees / 90))
    .copied()
    .filter(|_| degrees % 90 == 0)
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

fn raised(level: Level) -> (Level, u8) {
    set_aside!();
    match level {
        Level::Low => (Level::High, Level::High as u8),
        Level::High => (Level::Low, Level::Low as u8),
    }
}

fn posted(facing: Direction, text: &str) -> Sign {
    set_aside!();
    Sign {
        facing,
        shape: Shape::Label(text.to_owned(), opposite(&facing)),
        levels: vec![Level::High, Level::Low],
    }
}

fn read(sign: &Sign) -> String {
    set_aside!();
    format!("{:?} {:?} {:?}", sign.facing, sign.shape, sign.levels)
}

#[derive(Clone, Debug, PartialEq)]
struct Point {
    x: i32,
    y: i32,
}

#[derive(Clone, Debug)]
struct Label {
    text: String,
    at: Point,
    tags: Vec<String>,
    weight: Option<f64>,
}

#[derive(Clone, Copy, Debug)]
struct Pair(u8, bool);

#[derive(Debug)]
struct Marker;

#[derive(Debug)]
struct Wide {
    low: u64,
    high: i128,
    letter: char,
    parts: (u16, [u8; 3]),
}

mod shapes {
    /// Declared in a module of its own, with a field nothing outside can name.
    #[derive(Debug)]
    pub struct Circle {
        pub centre: super::Point,
        radius: u32,
    }

    impl Circle {
        pub fn new(centre: super::Point, radius: u32) -> Self {
            Circle { centre, radius }
        }
    }

    pub fn grown(circle: Circle, by: u32) -> Circle {
        crate::aside::set_aside!();
        Circle {
            centre: circle.centre,
            radius: circle.radius + by,
        }
    }

    pub fn radius(circle: &Circle) -> u32 {
        crate::aside::set_aside!();
        circle.radius
    }
}

fn moved(point: Point, by_x: i32, by_y: i32) -> Point {
    set_aside!();
    Point {
        x: point.x + by_x,
        y: point.y + by_y,
    }
}

fn distance(from: &Point, to: &Point) -> u32 {
    set_aside!();
    from.x.abs_diff(to.x) + from.y.abs_diff(to.y)
}

fn tagged(mut label: Label, tag: &str) -> Label {
    set_aside!();
    label.tags.push(tag.to_owned());
    label.weight = label.weight.map(|weight| weight * 2.0);
    label
}

fn flipped(pair: Pair, marker: Marker) -> (Pair, Marker) {
    set_aside!();
    (Pair(pair.0.wrapping_add(1), !pair.1), marker)
}

fn wide(low: u64) -> Wide {
    set_aside!();
    Wide {
        low,
        high: -i128::from(low),
        letter: '\u{1F600}',
        parts: (7, [1, 2, 3]),
    }
}

fn corners(points: &[Point]) -> Option<(Point, Point)> {
    set_aside!();
    let first = points.first()?;
    let lowest = points.iter().fold(first.clone(), |lowest, point| Point {
        x: lowest.x.min(point.x),
        y: lowest.y.min(point.y),
    });
    let highest = points.iter().fold(first.clone(), |highest, point| Point {
        x: highest.x.max(point.x),
        y: highest.y.max(point.y),
    });
    Some((lowest, highest))
}

fn path(steps: u8) -> Vec<Point> {
    set_aside!();
    (0..i32::from(steps))
        .map(|step| Point {
            x: step,
            y: step * step,
        })
        .collect()
}

fn enums() {
    let directions = [
        Direction::North,
        Direction::East,
        Direction::South,
        Direction::West,
    ];
    println!(
        "{:?} {:?} {:?}",
        directions.map(turned),
        directions.map(|direction| opposite(&direction)),
        [0, 270, 45].map(heading)
    );
    for shape in every_shape() {
        let twice = scaled(shape.clone(), 2.0);
        print!("{shape:?} {} ", area(&shape));
        match twice {
            Shape::Empty => println!("nothing"),
            Shape::Circle(radius) => println!("a circle of {radius}"),
            Shape::Rectangle { width, height } => println!("{width} by {height}"),
            Shape::Label(text, direction) => println!("{text} facing {direction:?}"),
        }
    }
    let Only::One { value } = bumped(Only::One { value: 41 });
    let (level, number) = raised(Level::Low);
    let sign = posted(Direction::East, "exit");
    println!("{value} {level:?} {number}");
    println!(
        "{:?} {} {:?} {:?} {:?}",
        raised(level),
        read(&sign),
        sign.facing,
        sign.shape,
        sign.levels
    );
    println!(
        "{} {}",
        turned(Direction::West) == Direction::North,
        scaled(Shape::Circle(1.0), 3.0) == Shape::Circle(3.0)
    );
}

fn structs() {
    let start = moved(Point { x: 0, y: 0 }, 0, 0);
    let there = moved(start.clone(), 3, -4);
    let label = Label {
        text: String::from("caf\u{e9}"),
        at: there.clone(),
        tags: vec![String::from("one")],
        weight: Some(1.25),
    };
    let again = tagged(label.clone(), "two");
    println!(
        "{start:?} {there:?} {} {again:?} {label:?} {} {}",
        distance(&start, &there),
        label.text,
        label.at.x
    );
    let bare = tagged(
        Label {
            text: String::new(),
            at: start.clone(),
            tags: Vec::new(),
            weight: None,
        },
        "",
    );
    let (pair, marker) = flipped(Pair(255, true), Marker);
    let wide = wide(u64::MAX);
    println!(
        "{bare:?} {pair:?} {} {} {marker:?} {} {} {:?} {:?}",
        pair.0, pair.1, wide.low, wide.high, wide.letter, wide.parts
    );
    println!("{:?} {:?} {:?}", corners(&path(4)), corners(&[]), path(3));
    let circle = shapes::grown(shapes::Circle::new(there, 2), 5);
    println!(
        "{circle:?} {} {:?} {}",
        shapes::radius(&circle),
        circle.centre,
        moved(start, 1, 1) == Point { x: 1, y: 1 }
    );
}

/// A struct that holds itself behind a box.
#[derive(Debug, Clone)]
struct Chain {
    label: String,
    next: Option<Box<Chain>>,
}

/// An enum that holds itself in a vector.
#[derive(Debug)]
enum Tree {
    Leaf(u32),
    Branch(Vec<Tree>),
}

fn chained(labels: &[String]) -> Option<Chain> {
    set_aside!();
    labels.iter().rev().fold(None, |next, label| {
        Some(Chain {
            label: label.clone(),
            next: next.map(Box::new),
        })
    })
}

fn chain_length(chain: &Chain) -> u32 {
    set_aside!();
    1 + chain.next.as_deref().map_or(0, chain_length)
}

fn grown(depth: u8) -> Tree {
    set_aside!();
    if depth == 0 {
        Tree::Leaf(1)
    } else {
        Tree::Branch(vec![
            grown(depth - 1),
            Tree::Leaf(u32::from(depth)),
            grown(depth - 1),
        ])
    }
}

fn total(tree: &Tree) -> u64 {
    set_aside!();
    match tree {
        Tree::Leaf(value) => u64::from(*value),
        Tree::Branch(children) => children.iter().map(total).sum(),
    }
}

fn holding_themselves() {
    let labels = vec![String::from("a"), String::from("b"), String::from("c")];
    let chain = chained(&labels);
    println!(
        "chained: {chain:?} {:?}",
        chain.as_ref().map(|first| first.label.as_str())
    );
    println!(
        "chain length: {:?} {:?}",
        chain.as_ref().map(chain_length),
        chained(&[]).as_ref().map(chain_length)
    );
    let tree = grown(2);
    println!("grown: {tree:?}");
    println!(
        "total: {} {}",
        total(&tree),
        total(&Tree::Branch(Vec::new()))
    );
}

pub fn main() {
    enums();
    structs();
    holding_themselves();
}

pub fn panic_case_overflow_in_a_variant() {
    bumped(Only::One { value: 255 });
}

pub fn panic_case_overflow_in_a_field() {
    moved(Point { x: i32::MAX, y: 0 }, 1, 0);
}
