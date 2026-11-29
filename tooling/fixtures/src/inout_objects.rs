//! A `&mut` of an object of the runtime's or of a slice handed to a function, a derived and a
//! written formatting impl, a hash through a `&mut` hasher, and `&mut self` through trait objects.

use std::collections::HashMap;
use std::collections::hash_map::DefaultHasher;
use std::fmt;
use std::hash::{Hash, Hasher};

#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
enum Shape {
    #[default]
    Dot,
    Line(i32),
    Rectangle {
        width: u8,
        height: u8,
    },
}

#[derive(Debug)]
struct Point {
    x: i32,
    y: i32,
}

struct Shown(u8);

impl fmt::Display for Shown {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "shown {}", self.0)
    }
}

struct Holder {
    values: Vec<i32>,
}

struct Keyed(u8);

impl Hash for Keyed {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.0.hash(state);
    }
}

trait Grow {
    fn grow(&mut self);
}

impl Grow for Vec<u8> {
    fn grow(&mut self) {
        self.push(9);
    }
}

trait Counter {
    fn bump(&mut self, by: u32);
    fn total(&self) -> u32;
}

struct Tally(u32);

impl Counter for Tally {
    fn bump(&mut self, by: u32) {
        self.0 += by;
    }

    fn total(&self) -> u32 {
        self.0
    }
}

fn push_one(values: &mut Vec<i32>) {
    values.push(1);
}

fn reset(values: &mut Vec<i32>) {
    *values = vec![7, 8];
}

fn forward(values: &mut Vec<i32>) {
    push_one(values);
    values.push(2);
}

fn shout(text: &mut String) {
    text.push('!');
}

fn double(values: &mut [i32]) {
    for value in values.iter_mut() {
        *value *= 2;
    }
}

fn fill(map: &mut HashMap<u8, Vec<u8>>, key: u8) {
    map.entry(key).or_default().push(key);
}

fn grow_twice<G: Grow>(grown: &mut G) {
    grown.grow();
    grown.grow();
}

fn show<T: fmt::Debug>(value: &T) -> String {
    format!("{value:?}")
}

fn bump_object(counter: &mut dyn Counter) {
    counter.bump(2);
}

pub fn main() {
    let mut values = vec![0];
    push_one(&mut values);
    forward(&mut values);
    println!("{values:?}");
    reset(&mut values);
    println!("{values:?}");
    let mut holder = Holder { values: vec![3] };
    push_one(&mut holder.values);
    println!("{:?}", holder.values);
    let mut text = String::from("hi");
    shout(&mut text);
    double(&mut values);
    let point = Point { x: 1, y: 2 };
    println!(
        "{point:?} {} {} {text} {values:?}",
        point.x + point.y,
        Shown(4)
    );

    let shapes = vec![
        Shape::Dot,
        Shape::Line(-3),
        Shape::Rectangle {
            width: 2,
            height: 5,
        },
    ];
    println!("{shapes:?} {:#?}", shapes.get(2));
    println!(
        "{} {:?} {}",
        show(&shapes),
        Shape::default(),
        shapes[1] < shapes[2]
    );
    let mut grown = vec![1u8];
    grow_twice(&mut grown);
    println!("{grown:?}");
    let mut map = HashMap::new();
    fill(&mut map, 4);
    fill(&mut map, 4);
    println!("{:?}", map.get(&4));
    let mut hasher = DefaultHasher::new();
    Keyed(3).hash(&mut hasher);
    let mut again = DefaultHasher::new();
    3u8.hash(&mut again);
    println!("{}", hasher.finish() == again.finish());

    let mut tally = Tally(1);
    bump_object(&mut tally);
    let mut boxed: Box<dyn Counter> = Box::new(Tally(10));
    boxed.bump(5);
    bump_object(&mut *boxed);
    let mut counters: Vec<Box<dyn Counter>> = vec![Box::new(Tally(0))];
    for counter in counters.iter_mut() {
        counter.bump(7);
    }
    println!(
        "{} {} {}",
        tally.total(),
        boxed.total(),
        counters[0].total()
    );
}
