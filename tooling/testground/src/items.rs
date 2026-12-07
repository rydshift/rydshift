//! Covers: fixtures::item_values, fixtures::constants, fixtures::const_values, fixtures::const_arguments,
//! fixtures::standard_hints, fixtures::index.
//! Items used as values: struct update, constants and statics, impls written by macros, const
//! items computed at compile time, a standard constant that is a tuple, const arguments, writes into local arrays, standard hints,
//! and indexing.

use std::marker::ConstParamTy;
use std::mem::Assume;

#[derive(Debug, Clone, Copy, PartialEq)]
struct ItemsPoint {
    x: i32,
    y: i32,
}

#[derive(Debug, Clone, Copy)]
struct Frame {
    origin: ItemsPoint,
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

const ITEMS_ORIGIN: ItemsPoint = ItemsPoint { x: 0, y: 0 };
const UNIT: Frame = Frame {
    origin: ITEMS_ORIGIN,
    size: (1, 1),
    cells: [1, 2, 3],
    scale: 1.0,
};
const PRIMES: [u32; 4] = [2, 3, 5, 7];
const PAIR: (i32, &str) = (7, "seven");
const ITEMS_EMPTY: Vec<u32> = Vec::new();
static ITEMS_TABLE: [u32; 4] = [10, 20, 30, 40];
static ITEMS_GREETING: &str = "hello";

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
    const CORNER: ItemsPoint = ItemsPoint { x: 1, y: 1 };
}

trait Shape {
    const BOUNDS: (u32, u32);
    const START: ItemsPoint;
}

struct Square;

impl Shape for Square {
    const BOUNDS: (u32, u32) = (4, 4);
    const START: ItemsPoint = ItemsPoint { x: 2, y: 2 };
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
        origin: ItemsPoint {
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
    let mut local = ITEMS_ORIGIN;
    local.x = 5;
    println!("origin = {ITEMS_ORIGIN:?} {local:?}");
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
    let mut grown = ITEMS_EMPTY;
    grown.push(1);
    let fresh = ITEMS_EMPTY;
    println!("empty = {grown:?} {fresh:?} {}", ITEMS_EMPTY.len());
    let mut rows = [ITEMS_EMPTY; 3];
    rows[0].push(4);
    rows[2].push(5);
    println!("rows = {rows:?} {}", ITEMS_EMPTY.len());
    const NO_NAME: Option<String> = None;
    let mut names = [NO_NAME; 2];
    names[1] = Some(String::from("set"));
    println!("names = {names:?}");
    let mut table = ITEMS_TABLE;
    table[3] = 0;
    println!(
        "static = {ITEMS_TABLE:?} {table:?} {ITEMS_GREETING} {}",
        ITEMS_TABLE.iter().sum::<u32>()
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

fn items_section() {
    struct_update();
    constants();
    macro_impls();
    associated();
    nested_options();
}

const LIMIT: u32 = 10;
const SQUARE: i32 = {
    let side = 7;
    side * side
};
const NAMES: [&str; 3] = ["ash", "birch", "cedar"];
const CONSTANTS_EMPTY: Vec<i32> = Vec::new();
const OUT_OF_BOUNDS: usize = 4;

#[derive(Debug)]
struct ConstantsPoint {
    x: i32,
    y: i32,
}

const CONSTANTS_ORIGIN: ConstantsPoint = ConstantsPoint { x: 0, y: -1 };

static CONSTANTS_GREETING: &str = "hello";
static CONSTANTS_TABLE: [u8; 4] = [1, 2, 4, 8];

fn constants_section() {
    println!("{} {} {:?}", LIMIT, SQUARE, char::UNICODE_VERSION);
    for name in NAMES {
        println!("{name}");
    }

    let mut first = CONSTANTS_EMPTY;
    first.push(1);
    let second = CONSTANTS_EMPTY;
    println!("{:?} {:?}", first, second);
    let mut rows: [Vec<i32>; 2] = [CONSTANTS_EMPTY; 2];
    rows[0].push(5);
    println!("{:?}", rows);

    let mut moved = CONSTANTS_ORIGIN;
    moved.x += 3;
    println!("{:?} {:?} {}", moved, CONSTANTS_ORIGIN, moved.y);

    println!(
        "{} {:?} {}",
        CONSTANTS_GREETING, CONSTANTS_TABLE, CONSTANTS_TABLE[3]
    );

    let mut grid = [[0u8; 3]; 2];
    grid[1][2] = 9;
    grid[0][0] += 1;
    println!("{:?}", grid);
}

fn write_at(values: &mut [i32; 3], position: usize) {
    values[position] = 0;
}

pub fn panic_case_write_past_the_end() {
    let mut values = [1, 2, 3];
    write_at(&mut values, 1);
    println!("{:?}", values);
    write_at(&mut values, OUT_OF_BOUNDS);
}

#[derive(PartialEq, Eq, ConstParamTy, Debug, Clone, Copy)]
pub enum Mode {
    Fast,
    Careful(u8),
}

#[derive(PartialEq, Eq, ConstParamTy, Debug, Clone, Copy)]
pub struct Limits {
    low: i32,
    high: i32,
}

fn moded<const MODE: Mode>() -> String {
    match MODE {
        Mode::Fast => String::from("fast"),
        Mode::Careful(level) => format!("careful {level}"),
    }
}

fn clamped<const LIMITS: Limits>(value: i32) -> i32 {
    value.clamp(LIMITS.low, LIMITS.high)
}

fn paired<const PAIR: (u8, bool)>() -> String {
    format!("{PAIR:?}")
}

fn listed<const LIST: [u8; 3]>() -> u32 {
    LIST.iter().map(|value| u32::from(*value)).sum()
}

#[derive(PartialEq, Eq, ConstParamTy)]
pub struct Named {
    name: &'static str,
    level: u8,
}

fn named<const NAMED: Named>() -> String {
    format!("{} {}", NAMED.name, NAMED.level)
}

fn summed<const BYTES: &'static [u8]>() -> usize {
    BYTES.iter().map(|byte| usize::from(*byte)).sum::<usize>() + BYTES.len()
}

fn pointed<const POINTED: &'static u8>() -> u8 {
    *POINTED
}

fn shown<const MODE: Mode>() -> String {
    format!("{MODE:?} {}", moded::<MODE>())
}

fn const_values_section() {
    println!(
        "{} {}",
        moded::<{ Mode::Fast }>(),
        moded::<{ Mode::Careful(3) }>()
    );
    println!(
        "{} {}",
        clamped::<{ Limits { low: 0, high: 10 } }>(42),
        clamped::<{ Limits { low: -5, high: 5 } }>(-9)
    );
    println!(
        "{} {}",
        paired::<{ (7, true) }>(),
        listed::<{ [1, 2, 3] }>()
    );
    println!("{}", shown::<{ Mode::Careful(9) }>());
    println!(
        "{}",
        named::<
            {
                Named {
                    name: "deep",
                    level: 4,
                }
            },
        >()
    );
    println!("{} {}", summed::<{ &[1, 2, 3] }>(), summed::<{ &[] }>());
    println!("{}", pointed::<{ &7 }>());
}

struct Scaled<const FACTOR: i8>;

impl<const FACTOR: i8> Scaled<FACTOR> {
    fn apply(&self, value: i32) -> i32 {
        value * i32::from(FACTOR)
    }
}

fn byte<const N: u8>() -> u8 {
    N
}

fn signed<const N: i16>() -> i16 {
    N
}

fn wide<const N: u64>() -> u64 {
    N
}

fn widest<const N: i128>() -> i128 {
    N
}

fn flag<const ON: bool>() -> &'static str {
    if ON { "on" } else { "off" }
}

fn letter<const C: char>() -> char {
    C
}

fn text<const TEXT: &'static str>() -> &'static str {
    TEXT
}

fn forwarded<const N: u8>() -> u16 {
    u16::from(byte::<N>()) + 1
}

fn assumed<const ASSUMPTIONS: Assume>() -> (bool, bool, bool, bool) {
    (
        ASSUMPTIONS.alignment,
        ASSUMPTIONS.lifetimes,
        ASSUMPTIONS.safety,
        ASSUMPTIONS.validity,
    )
}

fn const_arguments_section() {
    println!("{} {} {}", byte::<3>(), byte::<255>(), forwarded::<255>());
    println!("{} {}", signed::<{ -32768 }>(), signed::<7>());
    println!("{} {}", wide::<{ u64::MAX }>(), widest::<{ i128::MIN }>());
    println!("{} {}", flag::<true>(), flag::<false>());
    println!("{} {}", letter::<'z'>(), letter::<'\u{1f980}'>());
    println!("{} {}", text::<"hello">(), text::<"🦀 shift">());
    println!("{} {}", Scaled::<{ -3 }>.apply(5), Scaled::<127>.apply(2));
    println!("{:?}", assumed::<{ Assume::SAFETY }>());
}

fn hints_section() {
    println!("before");
    std::hint::spin_loop();
    println!("after");
}

pub mod inner {
    pub fn value() -> u32 {
        41
    }
}

fn indexing_section() {
    println!("index {}", inner::value() + 1);
}

pub fn main() {
    items_section();
    constants_section();
    const_values_section();
    const_arguments_section();
    hints_section();
    indexing_section();
}
