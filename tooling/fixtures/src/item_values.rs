#[derive(Debug, Clone, Copy, PartialEq)]
struct Point {
    x: i32,
    y: i32,
}

#[derive(Debug, Clone, Copy)]
struct Frame {
    origin: Point,
    size: (u32, u32),
    cells: [u8; 3],
    scale: f64,
}

#[derive(Debug, Clone)]
struct Profile {
    name: String,
    tags: Vec<String>,
    frame: Frame,
    level: u8,
}

const ORIGIN: Point = Point { x: 0, y: 0 };
const UNIT: Frame = Frame {
    origin: ORIGIN,
    size: (1, 1),
    cells: [1, 2, 3],
    scale: 1.0,
};
const PRIMES: [u32; 4] = [2, 3, 5, 7];
const PAIR: (i32, &str) = (7, "seven");
const EMPTY: Vec<u32> = Vec::new();
static TABLE: [u32; 4] = [10, 20, 30, 40];
static GREETING: &str = "hello";

// An impl written by a macro is an ordinary impl: its body decides, not the type's shape.
macro_rules! labelled {
    ($name:ident, $label:expr) => {
        impl std::fmt::Display for $name {
            fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                write!(formatter, "{}<{}>", $label, self.0)
            }
        }

        impl PartialEq for $name {
            fn eq(&self, other: &Self) -> bool {
                self.0 % 10 == other.0 % 10
            }
        }

        impl $name {
            fn doubled(&self) -> i32 {
                self.0 * 2
            }
        }
    };
}

#[derive(Debug)]
struct Meters(i32);

#[derive(Debug)]
struct Seconds(i32);

labelled!(Meters, "m");
labelled!(Seconds, "s");

struct Palette;

impl Palette {
    const BASE: [u8; 3] = [10, 20, 30];
    const CORNER: Point = Point { x: 1, y: 1 };
}

trait Shape {
    const BOUNDS: (u32, u32);
    const START: Point;
}

struct Square;

impl Shape for Square {
    const BOUNDS: (u32, u32) = (4, 4);
    const START: Point = Point { x: 2, y: 2 };
}

fn bounds_of<S: Shape>() -> (u32, u32) {
    let mut bounds = S::BOUNDS;
    bounds.0 += 1;
    bounds
}

fn struct_update() {
    let base = UNIT;
    let mut moved = Frame { scale: 2.5, ..base };
    moved.origin.x = 9;
    moved.size.0 = 4;
    moved.cells[1] = 200;
    println!("base = {base:?}");
    println!("moved = {moved:?}");
    println!("scale = {} {}", base.scale, moved.scale);
    let mut again = Frame {
        origin: Point {
            y: 3,
            ..moved.origin
        },
        ..moved
    };
    again.cells[0] = 0;
    println!("again = {again:?} {:?}", moved.cells);

    let first = Profile {
        name: String::from("ann"),
        tags: vec![String::from("a")],
        frame: UNIT,
        level: 1,
    };
    let mut second = Profile {
        name: String::from("bob"),
        level: 2,
        ..first.clone()
    };
    second.tags.push(String::from("b"));
    second.frame.cells[2] = 9;
    println!("first = {first:?}");
    println!("second = {second:?}");
    let third = Profile { level: 3, ..first };
    println!("third = {third:?}");
    println!(
        "levels = {} {} {}",
        second.name,
        third.name,
        second.level + third.level
    );
}

fn constants() {
    let mut local = ORIGIN;
    local.x = 5;
    println!("origin = {ORIGIN:?} {local:?}");
    let mut primes = PRIMES;
    primes[0] = 11;
    primes.reverse();
    println!("primes = {PRIMES:?} {primes:?}");
    let mut unit = UNIT;
    unit.cells[0] = 99;
    unit.size.1 = 8;
    println!("unit = {UNIT:?} {unit:?}");
    let mut pair = PAIR;
    pair.0 += 1;
    println!("pair = {PAIR:?} {pair:?}");
    let mut grown = EMPTY;
    grown.push(1);
    let fresh = EMPTY;
    println!("empty = {grown:?} {fresh:?} {}", EMPTY.len());
    let mut rows = [EMPTY; 3];
    rows[0].push(4);
    rows[2].push(5);
    println!("rows = {rows:?} {}", EMPTY.len());
    const NO_NAME: Option<String> = None;
    let mut names = [NO_NAME; 2];
    names[1] = Some(String::from("set"));
    println!("names = {names:?}");
    let mut table = TABLE;
    table[3] = 0;
    println!(
        "static = {TABLE:?} {table:?} {GREETING} {}",
        TABLE.iter().sum::<u32>()
    );
}

fn macro_impls() {
    let near = Meters(12);
    let far = Meters(42);
    println!("display = {near} {far} {}", Seconds(7));
    println!("equal = {} {}", near == far, Seconds(1) == Seconds(2));
    println!("debug = {near:?} {}", far.doubled() + Seconds(3).doubled());
}

fn associated() {
    let mut base = Palette::BASE;
    base[0] = 0;
    let mut corner = Palette::CORNER;
    corner.y = 7;
    println!(
        "palette = {:?} {base:?} {:?} {corner:?}",
        Palette::BASE,
        Palette::CORNER
    );
    let mut start = Square::START;
    start.x = -1;
    let mut bounds = Square::BOUNDS;
    bounds.1 = 0;
    println!(
        "square = {:?} {start:?} {:?} {bounds:?}",
        Square::START,
        Square::BOUNDS
    );
    println!(
        "generic = {:?} {:?} {:?}",
        bounds_of::<Square>(),
        bounds_of::<Square>(),
        Square::BOUNDS
    );
}

fn nested_options() {
    let outer: Option<Option<i32>> = Some(Some(1));
    let mut copy = outer;
    if let Some(inner) = &mut copy {
        *inner = None;
    }
    println!("nested = {outer:?} {copy:?}");
    let mut other = outer;
    if let Some(Some(number)) = &mut other {
        *number += 1;
    }
    println!("nested = {outer:?} {other:?}");
}

pub fn main() {
    struct_update();
    constants();
    macro_impls();
    associated();
    nested_options();
}
