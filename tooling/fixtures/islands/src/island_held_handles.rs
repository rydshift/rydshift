//! Generic structs and enums that hold values that stay in the island, handed to island functions,
//! given back by them and lent to them to change: one whose field is of its parameter, an enum, one
//! of a concrete field beside its parameter, one with a destructor of its own, each inside
//! containers and inside each other, and those of a linked crate that only it can build. Each value
//! moves with what holds it and drops once; one of a `Copy` type is copied with what holds it, and
//! what one borrows outlives the call that made it or stored it.

use std::collections::{BTreeMap, HashMap};
use std::panic::{AssertUnwindSafe, catch_unwind};

use fixtures_islands_hosted_dependency::{Group, Map};
use fixtures_islands_sealed_dependency::Wrapped;

/// Reads through a raw pointer, which sets the function around it aside.
macro_rules! set_aside {
    () => {
        let value = 0_u8;
        let pointer = &value as *const u8;
        let _ = unsafe { pointer.read() };
    };
}

/// A number on the heap, behind a raw pointer, with a label.
pub struct Cell {
    value: *mut i64,
    label: String,
}

impl Cell {
    fn new(label: &str, value: i64) -> Cell {
        Cell {
            value: Box::into_raw(Box::new(value)),
            label: label.to_owned(),
        }
    }

    pub fn get(&self) -> i64 {
        // SAFETY: `value` is the box `new` made, which only `drop` frees.
        unsafe { *self.value }
    }

    pub fn label(&self) -> String {
        self.label.clone()
    }
}

impl Drop for Cell {
    fn drop(&mut self) {
        println!("drop {} holding {}", self.label, self.get());
        // SAFETY: as in `get`, and nothing reads the box after this.
        drop(unsafe { Box::from_raw(self.value) });
    }
}

/// Where a text starts: a value of the island that translated code copies as `Copy` does.
#[derive(Clone, Copy)]
pub struct Start(*const u8);

impl Start {
    pub fn is(self, other: Start) -> bool {
        std::ptr::eq(self.0, other.0)
    }
}

/// A text it borrows, by where it starts and how long it is.
pub struct Borrowed<'text> {
    start: *const u8,
    length: usize,
    marker: std::marker::PhantomData<std::cell::Cell<&'text str>>,
}

impl<'text> Borrowed<'text> {
    pub fn of(text: &'text str) -> Borrowed<'text> {
        Borrowed {
            start: text.as_ptr(),
            length: text.len(),
            marker: std::marker::PhantomData,
        }
    }

    pub fn text(&self) -> String {
        // SAFETY: the text is borrowed for as long as this value lives.
        let bytes = unsafe { std::slice::from_raw_parts(self.start, self.length) };
        String::from_utf8_lossy(bytes).into_owned()
    }
}

/// A value of any type beside a number.
#[derive(Clone, Copy)]
pub struct Numbered<T> {
    pub number: u8,
    pub value: T,
}

pub enum Choice<L, R> {
    Left(L),
    Both { left: L, right: R },
    Neither,
}

/// A value the island keeps beside one of any type.
pub struct Beside<T> {
    pub cell: Cell,
    pub other: T,
}

/// A text the island borrows beside a value of any type.
pub struct Read<'text, T> {
    pub text: Borrowed<'text>,
    pub other: T,
}

/// Says it drops before what it holds does.
pub struct Noisy<T> {
    pub name: String,
    pub held: T,
}

impl<T> Drop for Noisy<T> {
    fn drop(&mut self) {
        println!("drop noisy {}", self.name);
    }
}

fn numbered(number: u8, label: &str) -> Numbered<Cell> {
    set_aside!();
    Numbered {
        number,
        value: Cell::new(label, i64::from(number)),
    }
}

fn label(cell: Numbered<Cell>) -> String {
    set_aside!();
    format!("{} {}", cell.number, cell.value.label)
}

/// The first of what is numbered, and how many more there were.
fn first(cells: Vec<Numbered<Cell>>) -> (Option<Numbered<Cell>>, usize) {
    set_aside!();
    let mut cells = cells.into_iter();
    let first = cells.next();
    (first, cells.count())
}

fn choose(choice: Choice<Cell, Numbered<Cell>>) -> Choice<Numbered<Cell>, Cell> {
    set_aside!();
    match choice {
        Choice::Left(value) => Choice::Left(Numbered { number: 1, value }),
        Choice::Both { left, right } => Choice::Both {
            left: Numbered {
                number: right.number,
                value: left,
            },
            right: right.value,
        },
        Choice::Neither => Choice::Neither,
    }
}

fn beside(beside: Beside<Vec<u16>>) -> Beside<Option<Cell>> {
    set_aside!();
    Beside {
        other: Some(Cell::new(
            "summed",
            beside.other.iter().copied().map(i64::from).sum(),
        )),
        cell: beside.cell,
    }
}

/// A noisy value as it came, or one that drops in the island.
fn kept(noisy: Noisy<Cell>, keep: bool) -> Option<Noisy<Cell>> {
    set_aside!();
    keep.then_some(noisy)
}

fn nested(cell: Numbered<Numbered<Box<Cell>>>) -> Numbered<[Cell; 1]> {
    set_aside!();
    Numbered {
        number: cell.number.wrapping_add(cell.value.number),
        value: [*cell.value.value],
    }
}

fn gathered(cells: BTreeMap<String, Numbered<Cell>>) -> HashMap<u8, Numbered<Cell>> {
    set_aside!();
    cells
        .into_values()
        .map(|cell| (cell.number, cell))
        .collect()
}

/// Puts another value in what it is lent, and gives back the one it held.
fn change(cell: &mut Numbered<Cell>, value: Cell) -> Cell {
    set_aside!();
    cell.number = cell.number.wrapping_add(1);
    std::mem::replace(&mut cell.value, value)
}

/// Takes the last of what it is lent and raises the number of each left, then may panic.
fn raise(cells: &mut Vec<Numbered<Cell>>, panics: bool) -> Option<Cell> {
    set_aside!();
    let last = cells.pop();
    for cell in cells.iter_mut() {
        cell.number = cell.number.wrapping_mul(2);
    }
    assert!(!panics, "{} are left", cells.len());
    last.map(|cell| cell.value)
}

fn turn(choice: &mut Choice<Cell, Cell>) {
    set_aside!();
    *choice = match std::mem::replace(choice, Choice::Neither) {
        Choice::Left(left) => Choice::Both {
            left,
            right: Cell::new("turned", 0),
        },
        Choice::Both { right, .. } => Choice::Left(right),
        Choice::Neither => Choice::Neither,
    };
}

fn started(text: &str) -> Numbered<Start> {
    set_aside!();
    Numbered {
        number: 1,
        value: Start(text.as_ptr()),
    }
}

/// How many of `starts` are where `start` is, which the caller still holds.
fn matching(starts: Vec<Numbered<Start>>, start: Numbered<Start>) -> usize {
    set_aside!();
    starts
        .iter()
        .filter(|other| other.value.is(start.value))
        .count()
}

fn read<'text>(text: &'text str, number: u8) -> Numbered<Borrowed<'text>> {
    set_aside!();
    Numbered {
        number,
        value: Borrowed::of(text),
    }
}

fn read_beside<'text>(text: &'text str, number: u8) -> Read<'text, u8> {
    set_aside!();
    Read {
        text: Borrowed::of(text),
        other: number,
    }
}

/// Has what it is lent borrow another text.
fn reread<'text>(read: &mut Numbered<Borrowed<'text>>, text: &'text str) {
    set_aside!();
    read.value = Borrowed::of(text);
}

fn unwrapped(wrapped: Wrapped<Cell>) -> Wrapped<Numbered<Cell>> {
    set_aside!();
    Wrapped::new(Numbered {
        number: 7,
        value: wrapped.value,
    })
}

/// Puts a value in a map only its crate can build.
fn added(mut map: Map<u8, Cell>, key: u8) -> Group<Cell> {
    set_aside!();
    map.insert(key, Cell::new("added", i64::from(key)));
    Group::Nested(Box::new(Group::Many(vec![map])))
}

fn described(cell: &Cell) -> String {
    format!("{}={}", cell.label(), cell.get())
}

fn described_choice(choice: &Choice<Cell, Cell>) -> String {
    match choice {
        Choice::Left(left) => format!("left {}", described(left)),
        Choice::Both { left, right } => {
            format!("both {} {}", described(left), described(right))
        }
        Choice::Neither => "neither".to_owned(),
    }
}

fn moved() {
    let one = numbered(1, "one");
    println!("{} {}", one.number, described(&one.value));
    println!("{}", label(one));
    let (head, rest) = first(vec![
        numbered(2, "two"),
        numbered(3, "three"),
        numbered(4, "four"),
    ]);
    println!("{rest} {:?}", head.as_ref().map(|head| head.number));
    drop(head);
    println!("{}", first(Vec::new()).0.is_none());
    match choose(Choice::Both {
        left: Cell::new("left", 5),
        right: numbered(6, "right"),
    }) {
        Choice::Both { left, right } => {
            println!(
                "{} {} {}",
                left.number,
                described(&left.value),
                described(&right)
            );
        }
        Choice::Left(_) | Choice::Neither => println!("wrong side"),
    }
    println!(
        "{}",
        matches!(
            choose(Choice::Left(Cell::new("alone", 7))),
            Choice::Left(Numbered { number: 1, .. })
        )
    );
    println!("{}", matches!(choose(Choice::Neither), Choice::Neither));
    let both = beside(Beside {
        cell: Cell::new("cell", 8),
        other: vec![1, 2, 3],
    });
    println!(
        "{} {:?}",
        described(&both.cell),
        both.other.as_ref().map(described)
    );
}

fn held_deeper() {
    let noisy = |name: &str| Noisy {
        name: name.to_owned(),
        held: Cell::new(name, 9),
    };
    println!("{}", kept(noisy("gone"), false).is_none());
    let noisy = kept(noisy("stays"), true);
    println!("{:?}", noisy.as_ref().map(|noisy| described(&noisy.held)));
    drop(noisy);
    let cell = nested(Numbered {
        number: 10,
        value: Numbered {
            number: 20,
            value: Box::new(Cell::new("deep", 30)),
        },
    });
    println!("{} {}", cell.number, described(&cell.value[0]));
    let mut cells = BTreeMap::new();
    cells.insert("b".to_owned(), numbered(11, "eleven"));
    cells.insert("a".to_owned(), numbered(12, "twelve"));
    // A hash map drops its entries in an order its hasher's random keys decide.
    let mut gathered: Vec<(u8, Numbered<Cell>)> = gathered(cells).into_iter().collect();
    gathered.sort_by_key(|(number, _)| *number);
    for (number, cell) in &gathered {
        println!("{number} {}", described(&cell.value));
    }
}

fn changed() {
    let mut cell = numbered(1, "before");
    let before = change(&mut cell, Cell::new("after", 2));
    println!(
        "{} {} {}",
        described(&before),
        cell.number,
        described(&cell.value)
    );
    let mut cells = vec![numbered(3, "x"), numbered(4, "y"), numbered(5, "z")];
    println!("{:?}", raise(&mut cells, false).as_ref().map(described));
    let caught = catch_unwind(AssertUnwindSafe(|| raise(&mut cells, true)));
    println!("{} {}", caught.is_err(), cells.len());
    for cell in &cells {
        println!("{} {}", cell.number, described(&cell.value));
    }
    let mut choice = Choice::Left(Cell::new("choice", 6));
    turn(&mut choice);
    println!("{}", described_choice(&choice));
    turn(&mut choice);
    println!("{}", described_choice(&choice));
}

fn copied() {
    let text = String::from("ab");
    let start = started(&text);
    let again = start;
    println!(
        "{}",
        matching(vec![start, again, started(&text[1..])], start)
    );
    println!("{}", matching(vec![started(&text[1..])], again));
}

fn borrowed() {
    let texts = ["one".repeat(2), "two".repeat(2)];
    let mut read = read(&texts[0], 1);
    let beside = read_beside(&texts[1], 2);
    let noise: Vec<String> = (0..40).map(|index| index.to_string().repeat(2)).collect();
    println!("{} {} {}", read.number, read.value.text(), noise.len());
    println!("{} {}", beside.other, beside.text.text());
    reread(&mut read, &texts[1]);
    let noise: Vec<String> = (0..40).map(|index| index.to_string().repeat(2)).collect();
    println!("{} {} {}", read.number, read.value.text(), noise.len());
}

fn linked() {
    let wrapped = unwrapped(Wrapped::new(Cell::new("wrapped", 1)));
    println!(
        "{} {}",
        wrapped.value.number,
        described(&wrapped.value.value)
    );
    let mut map = Map::new();
    map.insert(1_u8, Cell::new("mapped", 2));
    match added(map, 3) {
        Group::Nested(group) => match *group {
            Group::Many(maps) => println!("{}", maps.len()),
            Group::One(_) | Group::Nested(_) | Group::Held(_) => println!("wrong group"),
        },
        Group::One(_) | Group::Many(_) | Group::Held(_) => println!("wrong group"),
    }
}

pub fn main() {
    moved();
    held_deeper();
    changed();
    copied();
    borrowed();
    linked();
}
