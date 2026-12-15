//! Covers: fixtures_islands::island_borrows.
//! Borrows inside what an island function takes: text lent to be changed, a mutable reference in
//! an option, a tuple, an array, a vector and a struct, each written back to the place it names
//! whether the call returns or panics; borrows in every container of the standard library; what is
//! owned beside what is borrowed, which the function drops; what borrows for the rest of the run;
//! and what a value the function changes borrows itself.

use std::borrow::Cow;
use std::collections::{BTreeMap, BTreeSet, HashMap, VecDeque};

/// Reads through a raw pointer, which sets the function around it aside.
macro_rules! set_aside {
    () => {
        let value = 0_u8;
        let pointer = &value as *const u8;
        let _ = unsafe { pointer.read() };
    };
}

/// Says what it holds when it is dropped.
#[derive(Debug)]
pub struct Loud(String);

impl Drop for Loud {
    fn drop(&mut self) {
        println!("dropped {}", self.0);
    }
}

/// Places of several kinds a function changes, beside what it only reads.
#[derive(Debug)]
pub struct Places<'place> {
    count: &'place mut u32,
    names: &'place mut Vec<String>,
    row: &'place mut [u16],
    title: &'place str,
}

#[derive(Debug)]
pub struct Point {
    x: i32,
    y: i32,
}

/// One of several things a function may be lent to change.
#[derive(Debug)]
pub enum Target<'place> {
    Number(&'place mut i64),
    Point(&'place mut Point),
    Nothing,
}

/// A view of text that moves on as it is read.
#[derive(Debug)]
pub struct Cursor<'text> {
    rest: &'text str,
    read: u32,
}

/// Names that live for the rest of the run, and a list of numbers that does.
#[derive(Debug)]
pub struct Table {
    name: &'static str,
    numbers: &'static [u32],
}

pub fn shouted(text: &mut str) -> usize {
    set_aside!();
    text.make_ascii_uppercase();
    text.len()
}

pub fn bumped(count: Option<&mut u32>) -> u32 {
    set_aside!();
    count.map_or(0, |count| {
        *count += 1;
        *count
    })
}

pub fn swapped((left, right): (&mut u32, &mut u32)) {
    set_aside!();
    std::mem::swap(left, right);
}

pub fn scaled(points: [&mut Point; 2], by: i32) {
    set_aside!();
    for point in points {
        point.x *= by;
        point.y *= by;
    }
}

pub fn extended(lists: Vec<&mut Vec<u8>>) {
    set_aside!();
    for (index, list) in lists.into_iter().enumerate() {
        list.extend([index as u8; 3]);
    }
}

pub fn halves(split: (&mut [u16], &mut [u16])) {
    set_aside!();
    let (left, right) = split;
    left.reverse();
    right.sort_unstable();
}

pub fn filled(places: Places<'_>) -> usize {
    set_aside!();
    *places.count += places.row.len() as u32;
    places.names.push(places.title.to_owned());
    for cell in places.row.iter_mut() {
        *cell += 1;
    }
    places.names.len()
}

pub fn targeted(target: Target<'_>) -> &'static str {
    set_aside!();
    match target {
        Target::Number(number) => {
            *number = -*number;
            "number"
        }
        Target::Point(point) => {
            std::mem::swap(&mut point.x, &mut point.y);
            "point"
        }
        Target::Nothing => "nothing",
    }
}

pub fn changed_then_failed(count: Option<&mut u32>, text: &mut str, limit: u32) {
    set_aside!();
    text.make_ascii_lowercase();
    let Some(count) = count else { return };
    *count += 1;
    assert!(*count < limit, "{count} is past {limit}");
}

pub fn next_word<'text>(cursor: &mut Cursor<'text>) -> &'text str {
    set_aside!();
    let (word, rest) = cursor.rest.split_once(' ').unwrap_or((cursor.rest, ""));
    cursor.rest = rest;
    cursor.read += 1;
    word
}

pub fn advanced(text: &mut &str) -> Option<char> {
    set_aside!();
    let first = text.chars().next()?;
    *text = text.get(first.len_utf8()..)?;
    Some(first)
}

pub fn joined(texts: Vec<&str>) -> String {
    set_aside!();
    format!("{} of {}", texts.join("-"), texts.capacity() >= texts.len())
}

pub fn totals(
    rows: VecDeque<&[u32]>,
    named: HashMap<&str, &u32>,
    ordered: BTreeMap<&str, Vec<&str>>,
    kept: BTreeSet<&str>,
) -> String {
    set_aside!();
    let sums: Vec<u32> = rows.iter().map(|row| row.iter().sum()).collect();
    let mut names: Vec<_> = named.into_iter().collect();
    names.sort_unstable();
    format!("{sums:?} {names:?} {ordered:?} {kept:?}")
}

#[expect(clippy::boxed_local, reason = "the box crosses with what it holds")]
pub fn described(
    nested: Option<Result<(&str, u8), &str>>,
    boxed: Box<(&str, Loud)>,
    either: Cow<'_, str>,
) -> String {
    set_aside!();
    format!("{nested:?} {} {} {either}", boxed.0, boxed.1.0)
}

pub fn taken_with(pair: (Loud, &str), shown: &Loud) -> usize {
    set_aside!();
    println!("taken {} with {} beside {}", pair.0.0, pair.1, shown.0);
    pair.0.0.len() + pair.1.len()
}

pub fn chosen<'text>(texts: &[&'text str], pairs: &[(u8, &'text str)]) -> Vec<&'text str> {
    set_aside!();
    let picked = pairs.iter().filter(|(rank, _)| *rank > 1);
    texts
        .iter()
        .copied()
        .chain(picked.map(|(_, text)| *text))
        .collect()
}

pub fn summed(table: Table) -> u32 {
    set_aside!();
    table.numbers.iter().sum::<u32>() + table.name.len() as u32
}

pub fn longest(lists: (&'static [u32], Option<&'static Point>)) -> i64 {
    set_aside!();
    let offset = lists.1.map_or(0, |point| i64::from(point.x + point.y));
    i64::from(lists.0.iter().copied().max().unwrap_or(0)) + offset
}

static ORIGIN: Point = Point { x: 3, y: 4 };

pub fn main() {
    let mut text = String::from("caf\u{e9} au lait");
    println!("shouted: {} {text}", shouted(&mut text));
    println!(
        "shouted a part: {}",
        shouted(text.get_mut(..3).unwrap_or_default())
    );
    let mut boxed: Box<str> = "boxed".into();
    shouted(&mut boxed);
    println!("shouted a box: {boxed}");

    let mut count = 1;
    println!("bumped: {} {}", bumped(Some(&mut count)), bumped(None));
    println!("count: {count}");
    let mut counts = [10, 20];
    let [left, right] = &mut counts;
    swapped((left, right));
    println!("swapped: {counts:?}");
    let (mut near, mut far) = (Point { x: 1, y: 2 }, Point { x: 30, y: 40 });
    scaled([&mut near, &mut far], 2);
    println!("scaled: {near:?} {far:?}");
    let (mut first, mut second) = (vec![9], Vec::new());
    extended(vec![&mut first, &mut second]);
    println!("extended: {first:?} {second:?}");
    let mut row = [1, 2, 3, 9, 8, 7];
    halves(row.split_at_mut(3));
    println!("halves: {row:?}");

    let mut names = vec![String::from("one")];
    let length = filled(Places {
        count: &mut count,
        names: &mut names,
        row: &mut row[1..4],
        title: "two",
    });
    println!("filled: {length} {count} {names:?} {row:?}");
    let mut number = 7;
    println!(
        "targeted: {} {} {}",
        targeted(Target::Number(&mut number)),
        targeted(Target::Point(&mut near)),
        targeted(Target::Nothing)
    );
    println!("then: {number} {near:?}");

    let mut cursor = Cursor {
        rest: "read every word",
        read: 0,
    };
    println!(
        "words: {} {}",
        next_word(&mut cursor),
        next_word(&mut cursor)
    );
    println!("cursor: {cursor:?}");
    let mut rest = "\u{e9}t";
    println!("advanced: {:?} {rest}", advanced(&mut rest));
    println!(
        "then: {:?} {:?} {rest:?}",
        advanced(&mut rest),
        advanced(&mut rest)
    );

    println!("joined: {}", joined(vec!["a", "b", "c"]));
    let (ones, tens) = ([1, 2, 3], [10, 20]);
    println!(
        "totals: {}",
        totals(
            VecDeque::from([&ones[..], &tens]),
            HashMap::from([("first", &ones[0]), ("last", &tens[1])]),
            BTreeMap::from([("y", vec!["p", "q"]), ("x", Vec::new())]),
            BTreeSet::from(["m", "k"]),
        )
    );
    println!(
        "described: {}",
        described(
            Some(Ok(("inner", 1))),
            Box::new(("outer", Loud(String::from("owned in a box")))),
            Cow::Borrowed("borrowed"),
        )
    );
    println!(
        "described: {}",
        described(
            Some(Err("failed")),
            Box::new(("outer", Loud(String::from("owned in another")))),
            Cow::Owned(String::from("owned")),
        )
    );
    let shown = Loud(String::from("lent"));
    println!(
        "taken: {}",
        taken_with((Loud(String::from("given away")), "a borrow"), &shown)
    );
    println!("chosen: {:?}", chosen(&["a", "b"], &[(1, "c"), (2, "d")]));
    println!(
        "summed: {}",
        summed(Table {
            name: "four",
            numbers: &[1, 2, 3]
        })
    );
    println!("longest: {}", longest((&[5, 60, 7], Some(&ORIGIN))));
}

pub fn panic_case_what_was_changed_inside_another_value_stays_changed() {
    let mut count = 1;
    let mut text = String::from("LOUD");
    changed_then_failed(Some(&mut count), &mut text, 3);
    println!("after the first: {count} {text}");
    let held = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        changed_then_failed(Some(&mut count), &mut text, 3);
    }));
    println!("after the second: {} {count} {text}", held.is_err());
    changed_then_failed(Some(&mut count), &mut text, 3);
    println!("never printed");
}
