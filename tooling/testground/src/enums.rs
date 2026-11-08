//! Covers: fixtures::issue_enum_references, fixtures::enum_copies, fixtures::enum_discriminants,
//! fixtures::issue_enum_tag_field.
//! Enums: references to variants and their payloads, copies of variants, discriminants explicit
//! and implicit and their casts, and a field named like the generated tag.

use std::cmp::Ordering;
use std::collections::HashSet;
use std::mem;

#[derive(Debug, Clone, Copy, PartialEq)]
enum Direction {
    North,
    East,
    South,
    West,
}

#[derive(Debug)]
struct Ship {
    heading: Direction,
    log: Vec<Direction>,
}

fn turn(direction: &mut Direction) {
    *direction = match direction {
        Direction::North => Direction::East,
        Direction::East => Direction::South,
        Direction::South => Direction::West,
        Direction::West => Direction::North,
    };
}

fn turn_twice(direction: &mut Direction) {
    turn(direction);
    turn(direction);
}

fn set(direction: &mut Direction, to: Direction) -> Direction {
    std::mem::replace(direction, to)
}

fn swap(left: &mut Direction, right: &mut Direction) {
    std::mem::swap(left, right);
}

fn turn_if_north(direction: &mut Direction) -> bool {
    if *direction == Direction::North {
        *direction = Direction::South;
        true
    } else {
        false
    }
}

fn turn_all(directions: &mut [Direction]) {
    for direction in directions.iter_mut() {
        turn(direction);
    }
}

fn turn_present(direction: &mut Option<Direction>) {
    if let Some(direction) = direction {
        turn(direction);
    }
}

impl Ship {
    fn come_about(&mut self) {
        self.log.push(self.heading);
        turn_twice(&mut self.heading);
    }

    fn heading_mut(&mut self) -> &mut Direction {
        &mut self.heading
    }
}

fn references() {
    let mut direction = Direction::North;
    turn(&mut direction);
    println!("turn: {direction:?}");
    turn_twice(&mut direction);
    println!("turn twice: {direction:?}");
    let before = set(&mut direction, Direction::North);
    println!("set: {before:?} then {direction:?}");
    let mut other = Direction::South;
    swap(&mut direction, &mut other);
    println!("swap: {direction:?} {other:?}");
    let turned = turn_if_north(&mut other);
    println!("turn if north: {turned} {other:?}");
    let turned = turn_if_north(&mut other);
    println!("and again: {turned} {other:?}");
    let mut directions = [Direction::North, Direction::West];
    turn_all(&mut directions);
    println!("turn all: {directions:?}");
    turn(&mut directions[0]);
    println!("turn one: {directions:?}");
    let mut list = vec![Direction::East; 2];
    turn_all(&mut list);
    if let Some(last) = list.last_mut() {
        turn(last);
    }
    println!("turn a vector: {list:?}");
    let mut present = Some(Direction::East);
    turn_present(&mut present);
    let mut absent = None;
    turn_present(&mut absent);
    println!("turn present: {present:?} {absent:?}");
    let mut ship = Ship {
        heading: Direction::West,
        log: Vec::new(),
    };
    ship.come_about();
    turn(&mut ship.heading);
    *ship.heading_mut() = Direction::North;
    turn(ship.heading_mut());
    println!("ship: {ship:?}");
    let mut pair = (Direction::North, 1);
    turn(&mut pair.0);
    println!("in a tuple: {pair:?}");
    let reference = &mut direction;
    *reference = Direction::West;
    turn(reference);
    println!("through a binding: {direction:?}");
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Point {
    pub x: i32,
    pub y: i32,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Light {
    Red,
    Green,
    Blinking(u8),
}

#[derive(Debug, Clone, Copy)]
struct Tracked {
    last: Option<Point>,
    outcome: Result<Point, i32>,
}

fn copied_option() {
    let first = Some(Point { x: 1, y: 2 });
    let mut second = first;
    if let Some(point) = &mut second {
        point.x = 10;
    }
    println!("option = {first:?} {second:?}");

    let good: Result<Point, i32> = Ok(Point { x: 3, y: 4 });
    let mut other = good;
    if let Ok(point) = &mut other {
        point.y = 40;
    }
    println!("result = {good:?} {other:?}");

    let tracked = Tracked {
        last: first,
        outcome: good,
    };
    let mut changed = tracked;
    if let Some(point) = changed.last.as_mut() {
        point.y = 99;
    }
    if let Ok(point) = changed.outcome.as_mut() {
        point.x = 77;
    }
    println!("tracked = {tracked:?} {changed:?}");

    let pair = (Some(Point { x: 5, y: 5 }), 1);
    let mut pair_copy = pair;
    if let Some(point) = &mut pair_copy.0 {
        point.x = 50;
    }
    println!("pair = {pair:?} {pair_copy:?}");

    let nested = Some(Some(Point { x: 6, y: 6 }));
    let mut nested_copy = nested;
    if let Some(Some(point)) = &mut nested_copy {
        point.x = 60;
    }
    println!("nested = {nested:?} {nested_copy:?}");
}

fn straight_line_matches() {
    let light = Light::Green;
    match light {
        Light::Red => println!("red"),
        Light::Green => println!("green"),
        Light::Blinking(times) => println!("blinking {times}"),
    }
    let mut state = Light::Red;
    if state == Light::Red {
        state = Light::Blinking(3);
    }
    if let Light::Blinking(times) = state {
        println!("now blinking {times}");
    }
    let missing: Option<Point> = None;
    if let Some(point) = missing {
        println!("unexpected {}", point.x);
    } else {
        println!("missing");
    }
    let outcome: Result<i32, String> = Ok(4);
    match outcome {
        Ok(value) => println!("ok {value}"),
        Err(message) => println!("err {message}"),
    }
    let order = Ordering::Less;
    if order == Ordering::Greater {
        println!("greater");
    } else {
        println!("not greater {order:?}");
    }
}

fn copies() {
    copied_option();
    straight_line_matches();
    indexed_copies();
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Slot {
    Empty,
    Holding(Option<Point>),
    Pair(Point, Point),
}

fn pick<T: Copy>(items: &[Option<T>], index: usize) -> Option<T> {
    items[index]
}

pub fn indexed_copies() {
    let slots = vec![
        Slot::Holding(Some(Point { x: 1, y: 1 })),
        Slot::Pair(Point { x: 2, y: 2 }, Point { x: 3, y: 3 }),
        Slot::Empty,
    ];
    let mut first = slots[0];
    if let Slot::Holding(Some(point)) = &mut first {
        point.x = 100;
    }
    let mut second = slots[1];
    if let Slot::Pair(left, _) = &mut second {
        left.y = 200;
    }
    println!("slots = {slots:?}");
    println!("copies = {first:?} {second:?} {:?}", slots[2]);

    let options = [Some(Point { x: 7, y: 7 }), None];
    let mut picked = pick(&options, 0);
    if let Some(point) = picked.as_mut() {
        point.x = 70;
    }
    println!("picked = {options:?} {picked:?} {:?}", pick(&options, 1));

    let unit_option: Option<()> = Some(());
    let unit_copy = unit_option;
    let grid = [[Some(1_i64), None], [None, Some(4)]];
    let mut grid_copy = grid;
    grid_copy[0][0] = None;
    println!("misc = {unit_option:?} {unit_copy:?} {grid:?} {grid_copy:?}");
}

fn generic_discriminant<T>(value: &T) -> mem::Discriminant<T> {
    mem::discriminant(value)
}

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

fn discriminants() {
    println!(
        "generic {:?} {:?} {:?} {:?}",
        generic_discriminant(&Some(3u8)),
        generic_discriminant(&None::<u8>),
        generic_discriminant(&Result::<u8, u8>::Err(4)),
        generic_discriminant(&std::cmp::Ordering::Greater)
    );
    println!(
        "generic equal {} {} {:?}",
        generic_discriminant(&Some(1u8)) == generic_discriminant(&Some(2u8)),
        generic_discriminant(&Some(1u8)) == generic_discriminant(&None::<u8>),
        generic_discriminant(&5u32)
    );
    let generic_kinds: HashSet<mem::Discriminant<Option<u8>>> = [Some(1), None, Some(2)]
        .iter()
        .map(generic_discriminant)
        .collect();
    println!("generic kinds {}", generic_kinds.len());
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

#[derive(Debug, Clone, PartialEq)]
enum Event {
    Click { tag: u32, x: i32 },
    Key { tag: String },
    Plain,
}

fn tagged(event: &Event) -> String {
    match event {
        Event::Click { tag, x } => format!("click {tag} at {x}"),
        Event::Key { tag } => format!("key {tag}"),
        Event::Plain => "plain".to_owned(),
    }
}

fn tag_field() {
    let events = vec![
        Event::Click { tag: 7, x: -3 },
        Event::Key {
            tag: "Enter".to_owned(),
        },
        Event::Plain,
    ];
    for event in &events {
        println!("{} {:?}", tagged(event), event);
    }
    let mut changed = events[0].clone();
    if let Event::Click { tag, .. } = &mut changed {
        *tag += 1;
    }
    println!("{:?} {}", changed, changed == events[0]);
}

pub fn main() {
    references();
    copies();
    discriminants();
    tag_field();
}
