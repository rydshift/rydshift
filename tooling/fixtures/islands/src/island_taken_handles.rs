//! Containers of values that stay in the island, handed to island functions and lent to them to
//! change: a vector, an option, both sides of a result, a `ControlFlow`, a tuple, an array, a box
//! and a boxed slice, a range, and the values of an ordered and of a hash map. Each value is the
//! function's from the call on, dropped by the island where the function drops it, and what is
//! lent to change comes back as the function left it, also when it panics. One of a `Copy` type is
//! still the caller's. What such a value borrows of a parameter outlives the call that stored it.

use std::collections::{BTreeMap, HashMap};
use std::ops::{ControlFlow, Range};
use std::panic::{AssertUnwindSafe, catch_unwind};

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

/// Texts it borrows, by where each starts and how long it is.
pub struct Borrowed<'text> {
    texts: Vec<(*const u8, usize)>,
    marker: std::marker::PhantomData<std::cell::Cell<&'text str>>,
}

impl<'text> Borrowed<'text> {
    #[expect(clippy::new_without_default, reason = "a constructor the island runs")]
    pub fn new() -> Borrowed<'text> {
        Borrowed {
            texts: Vec::new(),
            marker: std::marker::PhantomData,
        }
    }

    pub fn add(&mut self, text: &'text str) {
        self.texts.push((text.as_ptr(), text.len()));
    }

    /// Takes a text that outlives those it holds.
    pub fn add_longer<'longer: 'text>(&mut self, text: &'longer str) {
        self.texts.push((text.as_ptr(), text.len()));
    }

    /// Moves what `other` borrows to the end of this.
    pub fn append(&mut self, other: Borrowed<'text>) {
        self.texts.extend(other.texts);
    }

    pub fn joined(&self) -> String {
        let mut joined = String::new();
        for (start, length) in &self.texts {
            // SAFETY: each is a text borrowed for as long as this value lives.
            let bytes = unsafe { std::slice::from_raw_parts(*start, *length) };
            joined.push_str(&String::from_utf8_lossy(bytes));
            joined.push('|');
        }
        joined
    }
}

fn cell(label: &str, value: i64) -> Cell {
    set_aside!();
    Cell::new(label, value)
}

/// Adds up what a vector holds, and drops each as it goes.
fn total(cells: Vec<Cell>) -> i64 {
    set_aside!();
    let mut total = 0_i64;
    for cell in cells {
        total = total.saturating_add(cell.get());
    }
    total
}

fn unwrapped(cell: Option<Cell>) -> i64 {
    set_aside!();
    cell.map_or(-1, |cell| cell.get())
}

fn either(result: Result<(String, Cell), Cell>) -> String {
    set_aside!();
    match result {
        Ok((text, cell)) => format!("ok {text} {}", cell.get()),
        Err(cell) => format!("err {}", cell.label()),
    }
}

fn flowed(flow: ControlFlow<Cell, u8>) -> ControlFlow<i64, u8> {
    set_aside!();
    match flow {
        ControlFlow::Continue(step) => ControlFlow::Continue(step),
        ControlFlow::Break(cell) => ControlFlow::Break(cell.get()),
    }
}

/// Keeps the first of an array and drops the rest.
fn first(cells: [Cell; 2]) -> Cell {
    set_aside!();
    let [first, _] = cells;
    first
}

/// A box, back as it came, and a boxed slice, reversed.
fn boxes(cell: Box<Cell>, row: Box<[Cell]>) -> (Box<Cell>, Box<[Cell]>) {
    set_aside!();
    let mut row = row.into_vec();
    row.reverse();
    (cell, row.into_boxed_slice())
}

fn indexed(labels: Vec<String>) -> BTreeMap<String, Cell> {
    set_aside!();
    labels
        .into_iter()
        .zip(1_i64..)
        .map(|(label, value)| {
            let cell = Cell::new(&label, value);
            (label, cell)
        })
        .collect()
}

/// Takes one out of an ordered map and gives back the rest beside it.
fn without(
    mut cells: BTreeMap<String, Cell>,
    label: &str,
) -> (BTreeMap<String, Cell>, Option<Cell>) {
    set_aside!();
    let found = cells.remove(label);
    (cells, found)
}

fn counted(cells: BTreeMap<u8, Vec<Cell>>) -> HashMap<u8, Cell> {
    set_aside!();
    let mut first = HashMap::new();
    for (key, cells) in cells {
        if let Some(cell) = cells.into_iter().next() {
            first.insert(key, cell);
        }
    }
    first
}

fn sum_of_hashed(cells: HashMap<u8, Cell>) -> i64 {
    set_aside!();
    cells.values().map(Cell::get).sum()
}

fn span(range: Range<Cell>) -> Range<Cell> {
    set_aside!();
    Cell::new("start", range.end.get())..Cell::new("end", range.start.get())
}

/// How many of `starts` are `start`: values of a `Copy` type, which the caller still holds.
fn matching(starts: Vec<Start>, start: Option<Start>) -> usize {
    set_aside!();
    starts
        .into_iter()
        .filter(|other| start.is_some_and(|start| start.is(*other)))
        .count()
}

fn starts(text: &str) -> Vec<Start> {
    set_aside!();
    let first = text.as_ptr();
    vec![Start(first), Start(first.wrapping_add(1)), Start(first)]
}

/// Puts a cell at the end of a vector it is lent, and takes the first out.
fn rotate(cells: &mut Vec<Cell>, next: Cell) -> Option<Cell> {
    set_aside!();
    cells.push(next);
    (cells.len() > 2).then(|| cells.remove(0))
}

fn replace(slot: &mut Option<Cell>, value: i64) {
    set_aside!();
    *slot = Some(Cell::new("replaced", value));
}

fn relabel(cells: &mut BTreeMap<String, Cell>, hashed: &mut HashMap<u8, Cell>) {
    set_aside!();
    if let Some((label, cell)) = cells.pop_first() {
        hashed.insert(u8::try_from(label.len()).unwrap_or(u8::MAX), cell);
    }
}

/// Swaps the cells of two rows of a slice, leaving their numbers.
fn swap(rows: &mut [(u8, Cell)]) {
    set_aside!();
    if let [(_, left), .., (_, right)] = rows {
        std::mem::swap(left, right);
    }
}

#[expect(clippy::ptr_arg, reason = "the vector itself is lent to the island")]
fn shift(starts: &mut Vec<Start>) {
    set_aside!();
    starts.rotate_left(1);
}

/// Changes the vector it is lent, and then panics with what it was handed.
fn interrupted(cells: &mut Vec<Cell>, handed: Vec<Cell>) {
    set_aside!();
    cells.pop();
    assert!(handed.is_empty(), "{} were handed", handed.len());
}

/// Borrows text inside a vector it is lent.
fn borrow_into<'text>(borrowed: &mut Vec<Borrowed<'text>>, text: &'text str) {
    set_aside!();
    let mut one = Borrowed::new();
    one.add(text);
    borrowed.push(one);
}

fn described(cell: &Cell) -> String {
    format!("{}={}", cell.label(), cell.get())
}

fn taken() {
    println!("{}", total(vec![cell("one", 1), cell("two", 2)]));
    println!("{} {}", total(Vec::new()), unwrapped(None));
    println!("{}", unwrapped(Some(cell("some", 3))));
    println!("{}", either(Ok(("left".to_owned(), cell("fine", 4)))));
    println!("{}", either(Err(cell("failed", 5))));
    println!("{:?}", flowed(ControlFlow::Break(cell("broke", 6))));
    println!("{:?}", flowed(ControlFlow::Continue(7)));
    println!("{}", described(&first([cell("head", 8), cell("tail", 9)])));
    let (boxed, row) = boxes(
        Box::new(cell("boxed", 10)),
        vec![cell("a", 11), cell("b", 12)].into_boxed_slice(),
    );
    println!(
        "{} {:?}",
        described(&boxed),
        row.iter().map(described).collect::<Vec<_>>()
    );
    let swapped = span(cell("low", 13)..cell("high", 14));
    println!("{} {}", described(&swapped.start), described(&swapped.end));
}

fn mapped() {
    let cells = indexed(vec![
        "pear".to_owned(),
        "apple".to_owned(),
        "fig".to_owned(),
    ]);
    println!("{:?}", cells.values().map(described).collect::<Vec<_>>());
    let (cells, found) = without(cells, "fig");
    println!("{} {:?}", cells.len(), found.as_ref().map(described));
    drop(found);
    let mut cells = cells;
    let mut grouped = BTreeMap::new();
    grouped.insert(1_u8, vec![cell("first", 1), cell("second", 2)]);
    grouped.insert(2_u8, Vec::new());
    let mut hashed = counted(grouped);
    println!("{} {}", hashed.len(), hashed.capacity() >= hashed.len());
    relabel(&mut cells, &mut hashed);
    println!("{} {}", cells.len(), hashed.len());
    println!("{:?}", hashed.get(&5).map(described));
    let mut built = HashMap::new();
    built.insert(9_u8, cell("built", 20));
    println!("{} {}", sum_of_hashed(built), sum_of_hashed(HashMap::new()));
    // A hash map drops its entries in an order its hasher's random keys decide.
    let mut left: Vec<(u8, Cell)> = hashed.into_iter().collect();
    left.sort_by_key(|(key, _)| *key);
}

fn changed() {
    let mut cells = vec![cell("one", 1)];
    println!("{:?}", rotate(&mut cells, cell("two", 2)).is_none());
    println!(
        "{:?}",
        rotate(&mut cells, cell("three", 3)).as_ref().map(described)
    );
    println!("{:?}", cells.iter().map(described).collect::<Vec<_>>());
    let mut slot = None;
    replace(&mut slot, 4);
    replace(&mut slot, 5);
    println!("{:?}", slot.as_ref().map(described));
    let mut rows = vec![(1, cell("left", 6)), (2, cell("right", 7))];
    swap(&mut rows);
    for (index, cell) in &rows {
        println!("{index} {}", described(cell));
    }
    let caught = catch_unwind(AssertUnwindSafe(|| {
        interrupted(&mut cells, vec![cell("handed", 8)]);
    }));
    println!("{} {}", caught.is_err(), cells.len());
    println!("{:?}", cells.first().map(described));
}

fn copied() {
    let text = String::from("ab");
    let mut starts = starts(&text);
    let first = starts.first().copied();
    println!("{}", matching(starts.clone(), first));
    println!("{}", matching(starts.clone(), first));
    shift(&mut starts);
    println!(
        "{}",
        starts
            .last()
            .copied()
            .is_some_and(|last| first.is_some_and(|first| first.is(last)))
    );
}

/// What an island value borrows through a parameter is there after the call that lent it.
fn stored() {
    let (one, two, three) = ("one".repeat(2), "two".repeat(2), "three".repeat(2));
    let mut borrowed = Borrowed::new();
    borrowed.add(&one);
    borrowed.add_longer(&two);
    let mut other = Borrowed::new();
    other.add(&three);
    borrowed.append(other);
    let noise: Vec<String> = (0..40).map(|index| index.to_string().repeat(3)).collect();
    println!("{} {}", borrowed.joined(), noise.len());
    let mut list = Vec::new();
    borrow_into(&mut list, &one);
    borrow_into(&mut list, &three);
    println!(
        "{:?}",
        list.iter().map(Borrowed::joined).collect::<Vec<_>>()
    );
}

pub fn main() {
    taken();
    mapped();
    changed();
    copied();
    stored();
}
