//! Covers: fixtures::projected_fields, fixtures::name_collisions.
//! Fields reached through projections and generic code, and names a program chooses that the
//! generated code also has a use for.

use std::fmt::Debug;
use std::iter::Fuse;

/// Takes from two iterators in turn, the rest of the longer once the shorter ends.
#[derive(Clone)]
struct Interleave<I, J> {
    left: Fuse<I>,
    right: Fuse<J>,
    left_next: bool,
}

fn interleave<I: IntoIterator, J: IntoIterator<Item = I::Item>>(
    left: I,
    right: J,
) -> Interleave<I::IntoIter, J::IntoIter> {
    Interleave {
        left: left.into_iter().fuse(),
        right: right.into_iter().fuse(),
        left_next: false,
    }
}

impl<I: Iterator, J: Iterator<Item = I::Item>> Iterator for Interleave<I, J> {
    type Item = I::Item;

    fn next(&mut self) -> Option<I::Item> {
        self.left_next = !self.left_next;
        if self.left_next {
            match self.left.next() {
                None => self.right.next(),
                item => item,
            }
        } else {
            match self.right.next() {
                None => self.left.next(),
                item => item,
            }
        }
    }
}

/// Remembers the last item its iterator gave.
#[derive(Debug)]
struct Remembering<I: Iterator> {
    inner: I,
    last: Option<I::Item>,
    taken: usize,
}

impl<I: Iterator> Remembering<I>
where
    I::Item: Clone,
{
    fn new(inner: I) -> Self {
        Remembering {
            inner,
            last: None,
            taken: 0,
        }
    }

    fn last_given(&self) -> Option<&I::Item> {
        self.last.as_ref()
    }
}

impl<I: Iterator> Iterator for Remembering<I>
where
    I::Item: Clone,
{
    type Item = I::Item;

    fn next(&mut self) -> Option<I::Item> {
        let item = self.inner.next()?;
        self.last = Some(item.clone());
        self.taken += 1;
        Some(item)
    }
}

/// Counts down to one.
#[derive(Debug)]
struct Countdown(u8);

impl Iterator for Countdown {
    type Item = u8;

    fn next(&mut self) -> Option<u8> {
        let current = self.0;
        self.0 = current.checked_sub(1)?;
        (current > 0).then_some(current)
    }
}

/// An item, or none yet.
#[derive(Debug)]
enum Slot<I: Iterator> {
    Empty,
    Held(I::Item),
}

fn first_slot<I: Iterator>(mut items: I) -> Slot<I> {
    match items.next() {
        Some(item) => Slot::Held(item),
        None => Slot::Empty,
    }
}

/// The items of an iterator, each holding the rest.
struct Chain<I: Iterator> {
    item: I::Item,
    rest: Option<Box<Chain<I>>>,
}

fn chained<I: Iterator>(mut items: I) -> Option<Chain<I>> {
    let item = items.next()?;
    Some(Chain {
        item,
        rest: chained(items).map(Box::new),
    })
}

fn chain_items<I: Iterator>(chain: &Chain<I>) -> Vec<&I::Item> {
    let mut items = vec![&chain.item];
    let mut rest = &chain.rest;
    while let Some(next) = rest {
        items.push(&next.item);
        rest = &next.rest;
    }
    items
}

/// What one slice holds that another does not: an iterator only of items it can compare.
struct Difference<'a, T> {
    items: std::slice::Iter<'a, T>,
    other: &'a [T],
}

impl<'a, T: PartialEq> Iterator for Difference<'a, T> {
    type Item = &'a T;

    fn next(&mut self) -> Option<&'a T> {
        let other = self.other;
        self.items.find(|item| !other.contains(item))
    }
}

/// What one of two slices holds that the other does not, as hashbrown's `SymmetricDifference`:
/// a chain of two differences, held where nothing bounds `T`.
struct SymmetricDifference<'a, T> {
    iter: std::iter::Chain<Difference<'a, T>, Difference<'a, T>>,
}

fn symmetric_difference<'a, T: PartialEq>(
    left: &'a [T],
    right: &'a [T],
) -> SymmetricDifference<'a, T> {
    let ahead = Difference {
        items: left.iter(),
        other: right,
    };
    let behind = Difference {
        items: right.iter(),
        other: left,
    };
    SymmetricDifference {
        iter: ahead.chain(behind),
    }
}

impl<'a, T: PartialEq> Iterator for SymmetricDifference<'a, T> {
    type Item = &'a T;

    fn next(&mut self) -> Option<&'a T> {
        self.iter.next()
    }
}

/// A time zone's offset from UTC, which every offset can be cloned as.
trait Offset: Sized + Clone + Debug {
    fn seconds(&self) -> i32;
}

/// A time zone whose offset is a type of its own, as chrono's `TimeZone` is.
trait TimeZone: Sized + Clone {
    type Offset: Offset;
    fn offset(&self) -> Self::Offset;
}

#[derive(Clone, Copy, Debug)]
struct FixedOffset(i32);

impl Offset for FixedOffset {
    fn seconds(&self) -> i32 {
        self.0
    }
}

impl TimeZone for FixedOffset {
    type Offset = FixedOffset;

    fn offset(&self) -> FixedOffset {
        *self
    }
}

/// A time with its zone's offset, cloned by a derive that bounds the offset by `Clone`, which
/// `TimeZone::Offset`'s own bound proves as well.
#[derive(Clone)]
struct DateTime<Tz: TimeZone> {
    at: i64,
    offset: Tz::Offset,
}

/// The local time of `time`, cloned in generic code.
fn local<Tz: TimeZone>(time: &DateTime<Tz>) -> (i64, DateTime<Tz>) {
    let copy = time.clone();
    (copy.at + i64::from(copy.offset.seconds()), copy)
}

/// The first two of `words`, the last a `Remembering` made in generic code kept, and how many
/// it took.
fn remembered<I: Iterator<Item = T>, T: Clone + Debug>(words: I) -> (Vec<T>, Option<T>, usize) {
    let mut remembering = Remembering::new(words);
    let taken: Vec<T> = remembering.by_ref().take(2).collect();
    let last = remembering.last_given().cloned();
    (taken, last, remembering.taken)
}

fn projected() {
    let woven = interleave(vec![1, 3, 5, 7], vec![2, 4]);
    let copy = woven.clone();
    println!("{:?}", woven.collect::<Vec<i32>>());
    println!("{:?}", copy.skip(1).collect::<Vec<i32>>());
    let words = interleave(["a", "c"], vec!["b", "d", "e"]);
    println!("{:?}", words.collect::<Vec<&str>>());

    let mut remembering =
        Remembering::new(vec![String::from("one"), String::from("two")].into_iter());
    println!("{:?}", remembering.next());
    println!("{:?}", remembering.last_given());
    let mut counting = Remembering::new(Countdown(3));
    counting.next();
    counting.next();
    println!("{counting:?}");
    println!("{:?}", remembered([3u8, 1, 4, 1].into_iter()));
    println!("{:?}", remembered(interleave(vec!['x'], vec!['y', 'z'])));

    println!("{:?}", first_slot(Countdown(2)));
    println!("{:?}", first_slot(Countdown(0)));

    if let Some(chain) = chained("abc".chars()) {
        println!("{:?}", chain_items(&chain));
    }
    println!(
        "{:?}",
        symmetric_difference(&[1, 2, 3, 4], &[3, 4, 5]).collect::<Vec<_>>()
    );
    let words = symmetric_difference(&["a", "b"], &["b", "c"]);
    println!("{:?}", words.map(|word| word.len()).sum::<usize>());
    let zone = FixedOffset(3600);
    let time: DateTime<FixedOffset> = DateTime {
        at: 10,
        offset: zone.offset(),
    };
    let (at, copy) = local(&time);
    println!("{at} {} {:?} {}", copy.at, copy.offset, time.clone().at);
}

mod helpers {
    pub fn helper() -> i32 {
        7
    }

    pub fn scale(value: i32) -> i32 {
        value * 3
    }
}

/// A type with the name of one the runtime exports.
#[derive(Debug, Clone, PartialEq)]
pub struct Range {
    low: i32,
    high: i32,
}

impl Range {
    fn width(&self) -> i32 {
        self.high - self.low
    }
}

/// A function with the name of one the runtime exports.
fn format(value: i32) -> String {
    let rendered = std::format!("<{value}>");
    rendered
}

/// Locals with the names of runtime functions the same body calls.
#[expect(
    clippy::unnecessary_literal_unwrap,
    reason = "the local named `some` has to hold an option the body then reads"
)]
fn runtime_names_as_locals(input: &str) -> Result<i32, String> {
    let ok = input.len();
    let err = "no digits";
    let some = Some(ok);
    let panic = 2;
    let parsed: i32 = input.parse().map_err(|_| err.to_string())?;
    let total = parsed + panic + i32::try_from(some.unwrap_or(0)).unwrap_or(0);
    Ok(total)
}

/// The first use of `helpers::helper` binds it for the module.
fn first_use() -> i32 {
    helpers::helper()
}

/// A later function names a local the same and still reaches the function by its path.
fn local_beside_an_import() -> i32 {
    let helper = 100;
    let scale = 2;
    helper + helpers::helper() + helpers::scale(scale)
}

/// Names of the shape the compiler makes up for its own parameters and temporaries.
fn compiler_shaped_names() -> i32 {
    let dictionary0 = 1;
    let argument = 2;
    let argument = argument + 3;
    let argument = argument * 2;
    let ordering = 4;
    let matched = 5;
    let value = [dictionary0, argument, ordering, matched]
        .iter()
        .map(|argument| argument + 1)
        .sum::<i32>();
    match value.cmp(&20) {
        std::cmp::Ordering::Less => value,
        std::cmp::Ordering::Equal | std::cmp::Ordering::Greater => value + ordering,
    }
}

const N: usize = 2;

/// A const parameter with the name of a constant of the module.
struct Row<const N: usize> {
    cells: [i32; N],
}

impl<const N: usize> Row<N> {
    fn filled(value: i32) -> Self {
        Row { cells: [value; N] }
    }

    fn width(&self) -> usize {
        N
    }
}

/// A function with a const parameter of its own, read as a length and as a value.
fn repeated<const N: usize>(value: i32) -> ([i32; N], usize) {
    ([value; N], N * 2)
}

/// A type parameter with the name of a type the runtime exports.
fn first_of<Option: Clone>(values: &[Option]) -> std::option::Option<Option> {
    values.first().cloned()
}

/// A shadowed loop label and a loop in a loop.
fn labels() -> i32 {
    let mut total = 0;
    'outer: for row in 0..4 {
        for column in 0..4 {
            if column > row {
                continue 'outer;
            }
            if row == 3 {
                break 'outer;
            }
            total += row * 10 + column;
        }
    }
    total
}

fn collisions() {
    let range = Range { low: 2, high: 9 };
    println!("range {:?} is {} wide", range, range.width());
    let builtin: Vec<i32> = (0..3).collect();
    println!("std range {builtin:?}");
    println!("format {}", format(5));
    println!("locals {:?}", runtime_names_as_locals("40"));
    println!("locals {:?}", runtime_names_as_locals("x"));
    println!("imports {} {}", first_use(), local_beside_an_import());
    println!("shapes {}", compiler_shaped_names());
    let three = Row::<3>::filled(4);
    let two = Row::<N>::filled(1);
    println!(
        "const {:?} {} {:?} {} {N}",
        three.cells,
        three.width(),
        two.cells,
        two.width()
    );
    println!("const fn {:?} {:?}", repeated::<3>(4), repeated::<N>(1));
    let inferred: ([i32; 4], usize) = repeated(9);
    println!("const fn inferred {inferred:?}");
    println!("type {:?} {:?}", first_of(&[7, 8]), first_of::<String>(&[]));
    println!("labels {}", labels());
}

pub fn main() {
    projected();
    collisions();
}
