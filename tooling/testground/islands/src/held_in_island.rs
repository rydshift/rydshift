//! Covers: fixtures_islands::island_handles, fixtures_islands::island_methods.
//! Values that stay in the island, and methods that run there. A type holding a raw pointer, or
//! a union, has no form in the generated code: translated code holds each by a handle, whatever
//! reads or builds its fields runs in the island, whatever only moves, copies, lends or keeps it
//! is translated, and the island drops it when translated code lets go, a destructor that panics
//! included; a formatter is lent to the island with its options. Such a value may borrow another
//! the island keeps, and the program may lend one for the rest of its run. Methods of a type's
//! own impl and of a trait's, with a receiver and without, in the type's module or another, are
//! island functions beside translated methods of the same impl, reached directly, generically
//! and through `dyn`.

use crate::aside::set_aside;
use std::fmt;

/// A number on the heap, behind a raw pointer, with a label.
pub struct Cell {
    value: *mut i64,
    label: String,
}

/// Where a cell's number is. Only the island has values of it, so its derived impls are the
/// island's too.
#[derive(Clone, Copy)]
struct Address(*mut i64);

impl Cell {
    pub fn new(label: &str, value: i64) -> Cell {
        Cell {
            value: Box::into_raw(Box::new(value)),
            label: label.to_owned(),
        }
    }

    fn address(&self) -> Address {
        Address(self.value)
    }

    pub fn get(&self) -> i64 {
        let Address(value) = self.address();
        // SAFETY: `value` is the box `new` made, which only `drop` frees.
        unsafe { *value }
    }

    pub fn set(&mut self, value: i64) {
        // SAFETY: as in `get`.
        unsafe { *self.value = value };
    }

    pub fn label(&self) -> String {
        self.label.clone()
    }

    pub fn into_value(self) -> i64 {
        self.get()
    }
}

impl Drop for Cell {
    fn drop(&mut self) {
        println!("drop {} holding {}", self.label, self.get());
        if self.label == "boom" {
            panic!("the cell called boom will not be dropped quietly");
        }
        // SAFETY: as in `get`, and nothing reads the box after this.
        drop(unsafe { Box::from_raw(self.value) });
    }
}

impl fmt::Debug for Cell {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("Cell")
            .field("label", &self.label)
            .field("value", &self.get())
            .finish()
    }
}

impl fmt::Display for Cell {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.pad(&format!("{}={}", self.label, self.get()))
    }
}

pub fn larger(left: Cell, right: Cell) -> Cell {
    if left.get() >= right.get() {
        left
    } else {
        right
    }
}

pub fn parse(label: &str, text: &str) -> Result<Cell, String> {
    text.parse::<i64>()
        .map(|value| Cell::new(label, value))
        .map_err(|error| format!("`{text}` is no number: {error}"))
}

pub fn holding(label: &str, value: i64) -> Option<Cell> {
    (value != 0).then(|| Cell::new(label, value))
}

/// Translated: it only lends the cells on.
pub fn total(cells: &[Cell]) -> i64 {
    cells.iter().map(|cell| cell.get()).sum()
}

pub fn replace(slot: &mut Cell, with: Cell) {
    *slot = with;
}

/// The cell holding the most, lent back. Translated.
pub fn largest(cells: &[Cell]) -> Option<&Cell> {
    cells.iter().max_by_key(|cell| cell.get())
}

struct Pair {
    left: Cell,
    right: Cell,
}

/// A text and where it starts, compared and cloned as the derives write it.
#[derive(Clone, PartialEq)]
pub struct Text {
    start: *const u8,
    text: String,
}

impl Text {
    pub fn of(text: &str) -> Text {
        let text = text.to_owned();
        Text {
            start: text.as_ptr(),
            text,
        }
    }

    pub fn text(&self) -> String {
        self.text.clone()
    }

    pub fn reader(&self) -> Reader<'_> {
        Reader {
            at: self.start,
            text: self,
        }
    }
}

/// Where a reader of a `Text` is: a value of the island that borrows another.
pub struct Reader<'text> {
    at: *const u8,
    text: &'text Text,
}

impl Reader<'_> {
    pub fn at_start(&self) -> bool {
        std::ptr::eq(self.at, self.text.start)
    }
}

/// The length of a text the program holds for the rest of its run.
pub fn kept_length(text: &'static Text) -> usize {
    text.text.len()
}

/// Where a text starts: a value of the island that translated code copies as `Copy` does, each
/// copy a value of its own that a change to another never reaches.
#[derive(Clone, Copy)]
pub struct Start(*const u8);

impl Start {
    pub fn of(text: &str) -> Start {
        Start(text.as_ptr())
    }

    pub fn is(self, other: Start) -> bool {
        std::ptr::eq(self.0, other.0)
    }

    pub fn advance(&mut self) {
        self.0 = self.0.wrapping_add(1);
    }
}

/// A translated value that holds a `Start`, copied part by part.
#[derive(Clone, Copy)]
pub struct Span {
    start: Start,
    length: usize,
}

/// The bits of a number, read as another.
pub union Bits {
    float: f32,
    integer: u32,
}

impl Bits {
    pub fn of(float: f32) -> Bits {
        Bits { float }
    }

    pub fn integer(&self) -> u32 {
        // SAFETY: every bit pattern is a `u32`.
        unsafe { self.integer }
    }
}

#[expect(
    clippy::clone_on_copy,
    reason = "a clone of a value the island copies is a copy of its own, which the fixture compares"
)]
fn handles() {
    let mut first = Cell::new("first", 10);
    first.set(32);
    {
        let second = Cell::new("second", 7);
        println!("{} {} leaving the block", second.label(), first.get());
    }
    let mut cells: Vec<Cell> = (1..=3)
        .map(|index| Cell::new(&format!("cell{index}"), index * 11))
        .collect();
    cells.push(Cell::new("pushed", 5));
    println!(
        "total {} largest {:?}",
        total(&cells),
        largest(&cells).map(Cell::label)
    );
    cells.sort_by_key(|cell| cell.get());
    println!(
        "{:?}",
        cells.iter().map(Cell::label).collect::<Vec<String>>()
    );
    let removed = cells.remove(1);
    drop(cells);
    let kept = larger(removed, Cell::new("small", 1));
    println!("kept {kept}");
    for (label, text) in [("parsed", "-12"), ("unparsed", "twelve")] {
        match parse(label, text) {
            Ok(cell) => println!("{cell}"),
            Err(message) => println!("{message}"),
        }
    }
    for value in [0, 4] {
        println!("{:?}", holding("held", value));
    }
    let mut slot = Cell::new("slot", 1);
    replace(&mut slot, Cell::new("replacement", 2));
    let mut other = Cell::new("other", 3);
    std::mem::swap(&mut slot, &mut other);
    println!("{slot} {other}");
    let pair = Pair {
        left: Cell::new("left", 100),
        right: Cell::new("right", 200),
    };
    println!("pair holds {}", pair.left.get() + pair.right.get());
    drop(pair);
    let shown = Cell::new("shown", 7);
    println!("[{shown}] [{shown:>12}] [{shown:*<12}] [{shown:^11.4}] {shown:?}");
    let several = vec![Cell::new("a", 1), Cell::new("b", -2)];
    println!("{several:#?} {:#?}", Some(&shown));
    drop(several);
    let hello = Text::of("hello");
    let copy = hello.clone();
    println!(
        "{} {} {} {:#010x}",
        copy.text(),
        copy == hello,
        hello != Text::of("world"),
        Bits::of(1.5).integer()
    );
    let kept: &'static Text = Box::leak(Box::new(Text::of("kept")));
    println!(
        "reading at its start {}, {} bytes kept for the run",
        hello.reader().at_start(),
        kept_length(kept)
    );
    let start = Start::of("start");
    let copied = start;
    let mut advanced = start;
    advanced.advance();
    println!(
        "a copy starts where the start does {}, an advanced one {}, a clone {}",
        copied.is(start),
        advanced.is(start),
        start.clone().is(start)
    );
    let span = Span { start, length: 5 };
    let mut moved = span;
    moved.start.advance();
    let starts = [start; 2];
    println!(
        "a span's copy {} of {}, a repeated start {}",
        moved.start.is(span.start),
        span.length,
        starts[1].is(start)
    );
    println!("first gives {}", first.into_value());
}

#[derive(Clone, Debug)]
struct Counter {
    count: u32,
    step: u8,
}

impl Counter {
    /// Translated.
    fn new(step: u8) -> Self {
        Counter { count: 0, step }
    }

    fn starting_at(count: u32) -> Counter {
        set_aside!();
        Counter { count, step: 1 }
    }

    fn width() -> u32 {
        std::mem::size_of::<u32>() as u32
    }

    fn peek(&self) -> u32 {
        set_aside!();
        self.count + u32::from(self.step)
    }

    fn advanced(self, times: u32) -> Self {
        set_aside!();
        Counter {
            count: self.count + times * u32::from(self.step),
            step: self.step,
        }
    }

    fn ahead_of(&self, other: &Counter) -> bool {
        set_aside!();
        self.count > other.count
    }

    fn r#match(&self, r#type: u32) -> bool {
        set_aside!();
        self.count == r#type
    }

    /// Translated, and reaches the island through the methods above.
    fn summary(&self) -> String {
        format!("{} then {}", self.count, self.peek())
    }
}

trait Shape {
    fn area(&self) -> f64;

    fn name(&self) -> String;

    fn sides() -> u8
    where
        Self: Sized;

    /// Translated for every shape.
    fn described(&self) -> String {
        format!("{} of {}", self.name(), self.area())
    }
}

struct Square(f64);

struct Circle {
    radius: f64,
}

impl Shape for Square {
    fn area(&self) -> f64 {
        set_aside!();
        self.0 * self.0
    }

    /// Translated, beside methods of the same impl that are not.
    fn name(&self) -> String {
        String::from("square")
    }

    fn sides() -> u8 {
        set_aside!();
        4
    }
}

impl Shape for Circle {
    /// Translated.
    fn area(&self) -> f64 {
        self.radius * self.radius * 3.0
    }

    fn name(&self) -> String {
        set_aside!();
        format!("circle of {}", self.radius)
    }

    fn sides() -> u8 {
        0
    }
}

mod inner {
    pub struct Meter {
        pub reading: i64,
    }

    impl Meter {
        pub fn doubled(&self) -> i64 {
            crate::aside::set_aside!();
            self.reading * 2
        }
    }

    pub mod deeper {
        /// An impl in another module than its type, which it names from where it is.
        impl super::Meter {
            pub fn halved(&self) -> i64 {
                crate::aside::set_aside!();
                self.reading / 2
            }
        }

        impl crate::held_in_island::Shape for super::Meter {
            fn area(&self) -> f64 {
                crate::aside::set_aside!();
                self.reading as f64
            }

            fn name(&self) -> String {
                String::from("meter")
            }

            fn sides() -> u8 {
                1
            }
        }
    }
}

fn measured<Measured: Shape>(shape: &Measured) -> String {
    format!("{} with {} sides", shape.described(), Measured::sides())
}

fn methods() {
    let counter = Counter::new(3);
    let later = counter.clone().advanced(4);
    println!(
        "{counter:?} {} {later:?} {} {}",
        counter.peek(),
        later.ahead_of(&counter),
        counter.ahead_of(&later)
    );
    println!(
        "{} {} {} {:?} {}",
        later.r#match(12),
        later.r#match(13),
        later.summary(),
        Counter::starting_at(40),
        Counter::width()
    );
    let meter = inner::Meter { reading: 21 };
    println!(
        "{} | {} | {} {} {}",
        measured(&Square(1.5)),
        measured(&Circle { radius: 2.0 }),
        meter.doubled(),
        meter.halved(),
        measured(&meter)
    );
    let shapes: [&dyn Shape; 2] = [&Square(2.0), &Circle { radius: 1.0 }];
    for shape in shapes {
        println!("{} {}", shape.name(), shape.area());
    }
}

pub fn main() {
    handles();
    methods();
}

pub fn panic_case_a_destructor_that_panics_in_the_island() {
    let boom = Cell::new("boom", 1);
    println!("made {}", boom.label());
    drop(boom);
    println!("not reached");
}

pub fn panic_case_overflow_in_a_method() {
    Counter::starting_at(u32::MAX).advanced(1);
}
