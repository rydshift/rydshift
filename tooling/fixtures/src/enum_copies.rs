use std::cmp::Ordering;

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

pub fn main() {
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
