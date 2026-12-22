//! Structs and enums that borrow, lent to island functions: the export holds what each field
//! borrows for the call and builds the value over it, by value, inside an option and a tuple,
//! one inside another, by position, over two lifetimes, of a variant with no fields, generic
//! over a type only a marker names, and behind a reference, as a reference to a tuple or to text
//! is, beside what is owned behind one; and
//! given back by them, each field written as what it borrows, of what was lent, of what lives
//! for the whole program, and in a vector, of one generic over a type too, as serde_json's
//! `Reference` is, borrowing what was lent or what was changed; and a `Cow` given back, borrowed
//! and owned. A struct generic over a type alone borrows only where that type does, as
//! regex-automata's tables are: lent owning its cells and given back borrowing them. One that
//! is changed in place, as an iterator over text is, keeps its borrows where they are only in
//! the island, which keeps it with what it borrows. One a cell holds, beside one lent directly,
//! is read and written whole in the cell.

use std::cell::{Cell, RefCell};

/// Reads through a raw pointer, which sets the function around it aside.
macro_rules! set_aside {
    () => {
        let value = 0_u8;
        let pointer = &value as *const u8;
        let _ = unsafe { pointer.read() };
    };
}

/// What was read, borrowed from the input or from scratch space, generic over what it reads.
#[derive(Debug)]
pub enum Reference<'input, 'scratch, T: ?Sized> {
    Borrowed(&'input T),
    Copied(&'scratch T),
}

/// The text up to the first escape, borrowed from `input`, or that text unescaped into
/// `scratch` where there is one.
pub fn read_text<'input, 'scratch>(
    input: &'input str,
    scratch: &'scratch mut String,
) -> Reference<'input, 'scratch, str> {
    set_aside!();
    match input.split_once('\\') {
        None => Reference::Borrowed(input),
        Some((before, after)) => {
            scratch.clear();
            scratch.push_str(before);
            scratch.push_str(after);
            Reference::Copied(scratch.as_str())
        }
    }
}

/// Rules over what they borrow, as a validator holds them.
#[derive(Debug, Clone, Copy)]
pub struct Rules<'rules> {
    pub names: &'rules [u16],
    pub message: Option<&'rules str>,
    pub limit: u8,
}

/// Borrowed text by position, beside a number.
#[derive(Debug, Clone, Copy)]
pub struct Labelled<'text>(pub &'text str, pub i32);

/// Two lifetimes, one per field.
#[derive(Debug)]
pub struct Pair<'left, 'right> {
    pub left: &'left str,
    pub right: &'right [String],
}

/// An enum that borrows in some variants and not others, one holding rules.
#[derive(Debug)]
pub enum Shape<'shape> {
    Empty,
    Named(&'shape str, Rules<'shape>),
    Sized {
        width: u32,
        label: Option<&'shape str>,
    },
}

fn checked(rules: Rules<'_>) -> String {
    set_aside!();
    let total: u32 = rules.names.iter().map(|name| u32::from(*name)).sum();
    let over = total > u32::from(rules.limit);
    format!("{total} over {}: {over} {:?}", rules.limit, rules.message)
}

fn maybe_checked(rules: Option<Rules<'_>>, extra: (Labelled<'_>, u8)) -> String {
    set_aside!();
    let (label, scale) = extra;
    let count = rules.map_or(0, |rules| rules.names.len());
    format!("{} {} {count} {scale}", label.0, label.1)
}

/// Text in a unit no field holds a value of, generic over it by a marker alone.
pub struct Measured<'text, U> {
    pub text: &'text str,
    pub unit: std::marker::PhantomData<U>,
}

/// A unit with no codec, which only a marker names.
pub struct Metres;

/// Lent one: its codec is generic over the unit, which it reads nothing of.
fn measured(measured: Measured<'_, Metres>) -> String {
    set_aside!();
    format!("{} metres", measured.text.len())
}

fn joined(pair: Pair<'_, '_>) -> String {
    set_aside!();
    format!("{}: {}", pair.left, pair.right.join("+"))
}

/// What a configuration owns, which the program drops once, as its own.
#[derive(Debug)]
pub struct Limits {
    pub names: Vec<String>,
    pub cap: u32,
}

impl Drop for Limits {
    fn drop(&mut self) {
        println!("limits of {} dropped", self.names.len());
    }
}

/// Owned beside a borrow behind a reference: the export moves its copy of what is owned into
/// what it lends, and lets go of it after the call without running its destructor.
fn configured(pair: &(&str, Limits), extra: &(Option<String>, &[u16])) -> String {
    set_aside!();
    format!(
        "{} {:?} {} {:?} {:?}",
        pair.0, pair.1.names, pair.1.cap, extra.0, extra.1
    )
}

/// A reference to what borrows: the export holds what it lends and hands over a reference to it.
fn referenced(pair: &(&str, &[u16]), rules: &Rules<'_>, word: &&str) -> String {
    set_aside!();
    format!("{} {:?} {} {word}", pair.0, pair.1, rules.limit)
}

fn described(shape: Shape<'_>) -> String {
    set_aside!();
    match shape {
        Shape::Empty => String::from("empty"),
        Shape::Named(name, rules) => format!("{name} with {}", checked(rules)),
        Shape::Sized { width, label } => format!("{width} wide, {label:?}"),
    }
}

/// A finding that names what it found by text that lives for the whole program.
#[derive(Debug)]
pub struct Finding {
    pub field: String,
    pub kind: &'static str,
}

fn findings(fields: &[String]) -> Vec<Finding> {
    set_aside!();
    fields
        .iter()
        .map(|field| Finding {
            field: field.clone(),
            kind: if field.is_empty() { "empty" } else { "named" },
        })
        .collect()
}

/// Rules over what it was lent, given back borrowing it.
fn first_rules(names: &[u16]) -> Rules<'_> {
    set_aside!();
    Rules {
        names: names.get(..1).unwrap_or_default(),
        message: Some("first"),
        limit: 1,
    }
}

/// An enum that borrows, given back.
fn shaped(name: &str, width: u32) -> Shape<'_> {
    set_aside!();
    if width == 0 {
        Shape::Named(
            name,
            Rules {
                names: &[],
                message: None,
                limit: 0,
            },
        )
    } else {
        Shape::Sized {
            width,
            label: Some(name),
        }
    }
}

/// Cells and how many of them make a row, owned or borrowed as `Cells` is.
#[derive(Debug)]
pub struct Table<Cells> {
    pub cells: Cells,
    pub stride: u8,
}

/// How many rows the table lent has.
fn table_rows(table: &Table<Vec<u32>>) -> usize {
    set_aside!();
    table.cells.len() / usize::from(table.stride.max(1))
}

/// A table over the cells lent and how many it read, or why it cannot be one.
fn table_of(cells: &[u32]) -> Result<(Table<&[u32]>, usize), String> {
    set_aside!();
    match cells.split_first() {
        Some((stride, rest)) => match u8::try_from(*stride) {
            Ok(stride) => Ok((
                Table {
                    cells: rest,
                    stride,
                },
                cells.len(),
            )),
            Err(_) => Err(format!("a stride of {stride} is too wide")),
        },
        None => Err(String::from("no stride")),
    }
}

/// Text borrowed where it is already upper case, and owned where it had to be made so.
fn upper(text: &str) -> std::borrow::Cow<'_, str> {
    set_aside!();
    if text.chars().all(|letter| !letter.is_lowercase()) {
        std::borrow::Cow::Borrowed(text)
    } else {
        std::borrow::Cow::Owned(text.to_uppercase())
    }
}

/// Bytes borrowed, or owned without their zeros.
fn unzeroed(bytes: &[u8]) -> std::borrow::Cow<'_, [u8]> {
    set_aside!();
    if bytes.contains(&0) {
        std::borrow::Cow::Owned(bytes.iter().copied().filter(|byte| *byte != 0).collect())
    } else {
        std::borrow::Cow::Borrowed(bytes)
    }
}

/// The characters of a text with where each starts, by its address against the text's, as
/// unicode-segmentation's grapheme indices are: changed in place, it keeps its borrow where it
/// is only in the island, which keeps it with the text it borrows.
pub struct Indices<'text> {
    start: usize,
    text: &'text str,
    at: usize,
}

pub fn indices(text: &str) -> Indices<'_> {
    set_aside!();
    Indices {
        start: text.as_ptr() as usize,
        text,
        at: 0,
    }
}

impl<'text> Iterator for Indices<'text> {
    type Item = (usize, &'text str);

    fn next(&mut self) -> Option<(usize, &'text str)> {
        set_aside!();
        let rest = self.text.get(self.at..)?;
        let width = rest.chars().next()?.len_utf8();
        let piece = rest.get(..width)?;
        self.at += width;
        Some((piece.as_ptr() as usize - self.start, piece))
    }
}

/// How many characters are left of indices handed over, lent as it borrows.
pub fn remaining(indices: Indices<'_>) -> usize {
    set_aside!();
    indices
        .text
        .get(indices.at..)
        .map_or(0, |rest| rest.chars().count())
}

/// Puts a label in the cell it was lent beside, which it was lent directly: what the cell held.
fn relabelled<'text>(slot: &Cell<Labelled<'text>>, next: Labelled<'text>) -> String {
    set_aside!();
    let before = slot.replace(next);
    format!("{} {}", before.0, before.1)
}

/// Raises the number of the label the cell holds, which the program changes between calls.
fn raised_label(shelf: &RefCell<Labelled<'_>>, by: i32) -> String {
    set_aside!();
    let mut held = shelf.borrow_mut();
    held.1 += by;
    format!("{} {}", held.0, held.1)
}

pub fn main() {
    let mut scratch = String::from("old");
    println!("{:?}", read_text("plain", &mut scratch));
    println!("{:?}", read_text("esc\\aped", &mut scratch));
    println!("scratch {scratch:?}");
    let names = [3_u16, 4];
    let lent = Rules {
        names: &names,
        message: None,
        limit: 9,
    };
    println!("{}", referenced(&("pair", &names), &lent, &"word"));
    let limits = Limits {
        names: vec![String::from("x"), String::from("y")],
        cap: 3,
    };
    println!(
        "{}",
        configured(
            &("limits", limits),
            &(Some(String::from("note")), &names[..])
        )
    );
    println!(
        "{}",
        configured(
            &(
                "none",
                Limits {
                    names: Vec::new(),
                    cap: 0
                }
            ),
            &(None, &[])
        )
    );
    for text in ["LOUD", "quiet"] {
        let cow = upper(text);
        println!("{cow} {}", matches!(cow, std::borrow::Cow::Borrowed(_)));
    }
    for bytes in [&[1_u8, 2][..], &[0, 3, 0]] {
        let cow = unzeroed(bytes);
        println!("{cow:?} {}", matches!(cow, std::borrow::Cow::Owned(_)));
    }
    println!("{:?}", findings(&[String::from("a"), String::new()]));
    let held = [7_u16, 8];
    println!("{:?}", first_rules(&held));
    println!("{:?}", first_rules(&[]));
    println!("{:?} {:?}", shaped("wide", 3), shaped("narrow", 0));
    let names = vec![3, 4, 5];
    let message = String::from("too many");
    let rules = Rules {
        names: &names,
        message: Some(&message),
        limit: 10,
    };
    println!("{}", checked(rules));
    println!(
        "{}",
        checked(Rules {
            names: &[],
            message: None,
            limit: 0,
        })
    );
    println!("{}", maybe_checked(Some(rules), (Labelled("label", -2), 7)));
    println!("{}", maybe_checked(None, (Labelled("", 0), 0)));
    println!(
        "{}",
        measured(Measured {
            text: "four",
            unit: std::marker::PhantomData,
        })
    );
    let words = vec![String::from("a"), String::from("bc")];
    println!(
        "{}",
        joined(Pair {
            left: "words",
            right: &words,
        })
    );
    println!("{}", described(Shape::Empty));
    println!("{}", described(Shape::Named("named", rules)));
    println!(
        "{}",
        described(Shape::Sized {
            width: 4,
            label: Some("wide"),
        })
    );
    // The value lent is the program's still, unchanged by the call.
    println!("{rules:?}");
    let owned = Table {
        cells: vec![1, 2, 3, 4, 5, 6],
        stride: 4,
    };
    println!("{} rows of {owned:?}", table_rows(&owned));
    let cells = [2_u32, 7, 8, 9];
    println!("{:?}", table_of(&cells));
    println!("{:?}", table_of(&[300, 1]));
    println!("{:?}", table_of(&[]));
    println!("{:?}", indices("aé€b").collect::<Vec<_>>());
    let text = String::from("xyz");
    let mut walking = indices(&text);
    println!("{:?} {:?}", walking.next(), walking.next());
    println!("{:?}", indices("").next());
    let mut walking = indices("abc");
    walking.next();
    println!("{} left", remaining(walking));
    let first = String::from("first");
    let second = String::from("second");
    let slot = Cell::new(Labelled(&first, 1));
    println!("{}", relabelled(&slot, Labelled(&second, 2)));
    let held = slot.into_inner();
    println!("{} {}", held.0, held.1);
    let shelf = RefCell::new(Labelled(&first, 3));
    println!("{}", raised_label(&shelf, 4));
    shelf.borrow_mut().1 += 10;
    println!("{}", raised_label(&shelf, 1));
}
