//! Values that stay in the island. A type that holds a raw pointer, or a union, has no form in
//! the generated code: its values live in the island, and translated code holds each by a
//! handle. Whatever reads or builds its fields is an island function; whatever only moves or
//! copies the value, lends it or keeps it in a collection is translated, and the island drops the
//! value when translated code lets go of it. A formatter is lent to the island for what formats such
//! a value, with its options, and what the island writes is written where it writes. Such a value
//! may borrow another the island keeps, and the program may lend one for the rest of its run. One
//! may borrow text the program lends the island function that makes it, which the island keeps
//! for as long as the value, given back to the island or not, lives.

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

    /// The label of the cell there is, which reads its field in the island, lent a copy of the
    /// cell inside the option the program lends.
    pub fn label_of(cell: Option<&Cell>) -> String {
        cell.map_or_else(String::new, |cell| cell.label.clone())
    }

    /// What `cell` holds, read through a reference to a borrow of it, as a closure over an
    /// iterator of borrowed cells is handed one.
    pub fn read_through(cell: &&Cell) -> i64 {
        // SAFETY: as in `get`.
        unsafe { *cell.value }
    }

    /// The number, the cell given up for it.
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

/// Whichever of the two holds more; the island drops the other.
pub fn larger(left: Cell, right: Cell) -> Cell {
    if left.get() >= right.get() {
        left
    } else {
        right
    }
}

/// A cell for a number in text, or why there is none.
pub fn parse(label: &str, text: &str) -> Result<Cell, String> {
    text.parse::<i64>()
        .map(|value| Cell::new(label, value))
        .map_err(|error| format!("`{text}` is no number: {error}"))
}

/// A cell when there is something to hold.
pub fn holding(label: &str, value: i64) -> Option<Cell> {
    (value != 0).then(|| Cell::new(label, value))
}

/// The sum of what the cells hold. Translated: it only lends them on.
pub fn total(cells: &[Cell]) -> i64 {
    cells.iter().map(|cell| cell.get()).sum()
}

/// Puts `with` where `slot` was, which drops what was there.
pub fn replace(slot: &mut Cell, with: Cell) {
    *slot = with;
}

/// The cell holding the most, lent back. Translated.
pub fn largest(cells: &[Cell]) -> Option<&Cell> {
    cells.iter().max_by_key(|cell| cell.get())
}

/// A pair of cells in a struct translated code builds.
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

    pub fn text(&self) -> String {
        self.text.text()
    }
}

/// The words of a text the program lent, from where the next one starts.
pub struct Words<'text> {
    next: *const u8,
    text: &'text str,
}

pub fn words(text: &str) -> Words<'_> {
    Words {
        next: text.as_ptr(),
        text,
    }
}

/// The words of a text with none that is empty, or why not.
pub fn checked_words(text: &str) -> Result<Words<'_>, String> {
    if text.split(' ').any(str::is_empty) {
        return Err(format!("{text:?} has an empty word"));
    }
    Ok(words(text))
}

/// The words, past the first.
pub fn skipped(mut words: Words<'_>) -> Words<'_> {
    words.next_word();
    words
}

impl<'text> Words<'text> {
    pub fn next_word(&mut self) -> Option<&'text str> {
        let offset = self.next.addr().wrapping_sub(self.text.as_ptr().addr());
        let rest = self.text.get(offset..).filter(|rest| !rest.is_empty())?;
        let word = rest.split(' ').next().unwrap_or(rest);
        let skipped = word.len().saturating_add(1).min(rest.len());
        self.next = self.next.wrapping_add(skipped);
        Some(word)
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

fn show(cell: &Cell) {
    println!("{} = {}", cell.label(), cell.get());
}

#[expect(
    clippy::clone_on_copy,
    reason = "a clone of a value the island copies is a copy of its own, which the fixture compares"
)]
pub fn main() {
    let mut first = Cell::new("first", 10);
    show(&first);
    first.set(32);
    show(&first);
    {
        let second = Cell::new("second", 7);
        show(&second);
        println!("leaving the block");
    }
    println!("after the block");

    let mut cells: Vec<Cell> = (1..=3)
        .map(|index| Cell::new(&format!("cell{index}"), index * 11))
        .collect();
    cells.push(Cell::new("pushed", 5));
    println!("total {}", total(&cells));
    if let Some(most) = largest(&cells) {
        println!("largest is {}", most.label());
    }
    let over_twenty: Vec<String> = cells
        .iter()
        .filter(|cell| Cell::read_through(cell) > 20)
        .map(Cell::label)
        .collect();
    println!("over twenty {over_twenty:?}");
    println!(
        "{:?} {:?}",
        Cell::label_of(cells.first()),
        Cell::label_of(None)
    );
    cells.sort_by_key(|cell| cell.get());
    let order: Vec<String> = cells.iter().map(|cell| cell.label()).collect();
    println!("sorted {order:?}");
    let removed = cells.remove(1);
    println!("removed {}", removed.label());
    drop(cells);
    println!("cells dropped");

    let kept = larger(removed, Cell::new("small", 1));
    show(&kept);

    match parse("parsed", "-12") {
        Ok(cell) => show(&cell),
        Err(message) => println!("{message}"),
    }
    match parse("unparsed", "twelve") {
        Ok(cell) => show(&cell),
        Err(message) => println!("{message}"),
    }
    for value in [0, 4] {
        match holding("held", value) {
            Some(cell) => show(&cell),
            None => println!("nothing held for {value}"),
        }
    }

    let mut slot = Cell::new("slot", 1);
    replace(&mut slot, Cell::new("replacement", 2));
    show(&slot);
    let mut other = Cell::new("other", 3);
    std::mem::swap(&mut slot, &mut other);
    show(&slot);
    show(&other);

    let pair = Pair {
        left: Cell::new("left", 100),
        right: Cell::new("right", 200),
    };
    println!("pair holds {}", pair.left.get() + pair.right.get());
    drop(pair);

    let shown = Cell::new("shown", 7);
    println!("[{shown}] [{shown:>12}] [{shown:*<12}] [{shown:^11.4}]");
    println!("{shown:?}");
    println!("{shown:#?}");
    let several = vec![Cell::new("a", 1), Cell::new("b", -2)];
    println!("{several:?}");
    println!("{several:#?}");
    println!("{:#?}", Some(&shown));
    drop(several);
    drop(shown);

    let hello = Text::of("hello");
    let copy = hello.clone();
    println!("{} equal {}", copy.text(), copy == hello);
    println!("hello differs from world {}", hello != Text::of("world"));
    let reader = hello.reader();
    println!(
        "reading {} at its start {}",
        reader.text(),
        reader.at_start()
    );
    let lent = String::from("lent to the island");
    let mut read = words(&lent);
    println!("the first word {:?}", read.next_word());
    let mut rest = skipped(read);
    while let Some(word) = rest.next_word() {
        println!("then {word:?}");
    }
    #[expect(
        clippy::drop_non_drop,
        reason = "the fixture lets go of the island's handle here, before what follows"
    )]
    drop(rest);
    for text in ["two words", "an  empty"] {
        match checked_words(text) {
            Ok(mut checked) => println!("checked, first {:?}", checked.next_word()),
            Err(error) => println!("refused: {error}"),
        }
    }
    let many: Vec<Words<'_>> = ["a b", "c"].into_iter().map(words).collect();
    println!(
        "{:?}",
        many.into_iter()
            .map(|mut each| each.next_word())
            .collect::<Vec<_>>()
    );
    let kept: &'static Text = Box::leak(Box::new(Text::of("kept")));
    println!("{} bytes kept for the run", kept_length(kept));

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

    let bits = Bits::of(1.5);
    println!("1.5 is {:#010x}", bits.integer());

    println!("first gives {}", first.into_value());
    println!("end of main");
}

pub fn panic_case_a_destructor_that_panics_in_the_island() {
    let boom = Cell::new("boom", 1);
    println!("made {}", boom.label());
    drop(boom);
    println!("not reached");
}
