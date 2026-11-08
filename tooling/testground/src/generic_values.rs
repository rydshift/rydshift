//! Covers: fixtures::generic_options, fixtures::generic_items, fixtures::issue_generics,
//! fixtures::traits_generics.
//! Generic values: `Option`'s methods on a payload that is a type parameter, a reference to one,
//! or another option, and on locals that start as a literal; items that leave nothing of their
//! own (trait aliases, generic constants, type aliases and traits with const parameters); and the
//! basics of generic code: operator bounds at numbers and the crate's types, `impl Trait` in
//! argument and return, `dyn` references and boxes, a trait's constants and constructors.

mod basics;

use std::fmt::{self, Debug, Display, Formatter};

fn unwrap_it<T>(value: Option<T>) -> T {
    value.unwrap()
}

fn expect_it<T>(value: Option<T>) -> T {
    value.expect("a value")
}

fn or_fallback<T>(value: Option<T>, fallback: T) -> T {
    value.unwrap_or(fallback)
}

fn or_computed<T: Clone>(value: Option<T>, fallback: &T) -> T {
    value.unwrap_or_else(|| fallback.clone())
}

fn or_default<T: Default>(value: Option<T>) -> T {
    value.unwrap_or_default()
}

fn twice<T: Clone>(value: Option<&T>) -> Option<(T, T)> {
    value.map(|inner| (inner.clone(), inner.clone()))
}

fn first_copied<T: Copy>(values: &[T]) -> Option<T> {
    let first = *values.first()?;
    Some(first)
}

fn is_wanted<T: PartialEq>(value: Option<&T>, wanted: &T) -> bool {
    value.is_some_and(|inner| inner == wanted)
}

fn is_absent_or<T: PartialEq>(value: Option<&T>, wanted: &T) -> bool {
    value.is_none_or(|inner| inner == wanted)
}

fn first_if_last<T: Clone + PartialEq>(values: &[T]) -> Option<T> {
    values.first().and_then(|first| {
        values
            .last()
            .filter(|last| *last == first)
            .map(|_| first.clone())
    })
}

fn by_match<T>(value: Option<T>, fallback: T) -> T {
    match value {
        Some(inner) => inner,
        None => fallback,
    }
}

fn inner_is_none<T>(value: Option<Option<T>>) -> bool {
    value.is_some_and(|inner| inner.is_none())
}

fn flat<T>(value: Option<Option<T>>) -> Option<T> {
    value.flatten()
}

fn cloned_out<T: Clone>(value: Option<&T>) -> Option<T> {
    value.cloned()
}

fn count<T>(value: Option<T>) -> usize {
    value.iter().count()
}

fn paired<Left, Right>(left: Option<Left>, right: Option<Right>) -> Option<(Left, Right)> {
    left.zip(right)
}

fn or_error<T>(value: Option<T>, message: &str) -> Result<T, String> {
    value.ok_or(message.to_owned())
}

fn length_or<T>(value: Option<Vec<T>>, fallback: usize) -> usize {
    value.map_or(fallback, |items| items.len())
}

/// Locals that start as a literal: TypeScript narrows each to the literal's type until the
/// next assignment.
fn literal_locals() {
    let mut nested: Option<Option<i32>> = Some(None);
    println!("{:?} {:?}", nested.unwrap(), nested.unwrap_or(Some(1)));
    nested = Some(Some(3));
    println!("{:?} {}", nested.flatten(), nested.unwrap().unwrap_or(0));
    nested = None;
    println!("{:?} {:?}", nested.flatten(), nested.unwrap_or(Some(2)));
    let mut unit: Option<()> = Some(());
    println!("{:?} {:?}", unit.unwrap(), unit.map(|()| 1));
    unit = None;
    println!("{:?}", unit.map(|()| 1));
    let mut absent: Option<i32> = None;
    let mut word: Option<&str> = None;
    println!(
        "{} {:?} {:?} {:?}",
        absent.unwrap_or(5),
        absent.map(|value| value + 1),
        absent.zip(Some("x")),
        Some(1).zip(word)
    );
    println!(
        "{:?} {:?} {} {}",
        absent.or(Some(2)),
        absent.ok_or("absent"),
        absent.iter().count(),
        word.unwrap_or_default().len()
    );
    absent = Some(7);
    word = Some("held");
    println!(
        "{} {:?} {:?} {}",
        absent.unwrap_or(5),
        absent.zip(word),
        absent.ok_or("absent"),
        word.unwrap_or_default().len()
    );
}

fn options() {
    literal_locals();
    println!(
        "{:?} {:?} {} {}",
        first_copied(&[7, 8]),
        first_copied::<f64>(&[]),
        unwrap_it(Some(3)),
        expect_it(Some("text"))
    );
    println!(
        "{} {} {}",
        or_fallback(None, 4),
        or_fallback(Some(5), 4),
        or_computed(None, &String::from("made"))
    );
    println!(
        "{} {} {:?}",
        or_computed(Some(String::from("held")), &String::from("made")),
        or_default::<i32>(None),
        or_default(Some("set"))
    );
    println!(
        "{:?} {:?} {:?}",
        or_default::<&str>(None),
        or_default::<&[i32]>(None),
        or_default::<Vec<String>>(None)
    );
    println!(
        "{:?} {:?}",
        twice(Some(&String::from("a"))),
        twice::<i32>(None)
    );
    println!(
        "{} {} {} {} {}",
        is_wanted(Some(&5), &5),
        is_wanted(Some(&5), &6),
        is_wanted(None, &6),
        is_absent_or(Some(&5), &6),
        is_absent_or(None, &6)
    );
    println!(
        "{:?} {:?} {:?}",
        first_if_last(&[1, 2, 1]),
        first_if_last(&[1, 2, 3]),
        first_if_last::<i32>(&[])
    );
    println!(
        "{} {} {} {}",
        by_match(Some("x"), "y"),
        by_match(None, "y"),
        inner_is_none(Some(None::<i32>)),
        inner_is_none(Some(Some(1)))
    );
    println!(
        "{} {:?} {:?} {:?}",
        inner_is_none(None::<Option<i32>>),
        flat(Some(Some(7))),
        flat(Some(None::<i32>)),
        flat(Some(Some(None::<i32>)))
    );
    println!(
        "{:?} {:?} {:?}",
        unwrap_it(Some(None::<i32>)),
        unwrap_it(Some(Some(()))),
        or_fallback(None, ())
    );
    println!(
        "{:?} {:?}",
        paired(Some(1), Some(None::<bool>)),
        paired(Some(1), None::<bool>)
    );
    println!(
        "{:?} {:?}",
        or_error(Some(2), "absent"),
        or_error(None::<i32>, "absent")
    );
    println!(
        "{} {}",
        length_or(Some(vec![1, 2, 3]), 9),
        length_or(None::<Vec<i32>>, 9)
    );
    println!(
        "{:?} {:?} {} {}",
        cloned_out(Some(&vec![1, 2])),
        cloned_out(Some(&None::<i32>)),
        count(Some(None::<i32>)),
        count(None::<i32>)
    );
}

pub trait Shown = Display;
pub trait Listed = Debug + Clone;
pub trait Bytes = Iterator<Item = u8>;
pub trait Comparable<T> = PartialEq<T> + PartialOrd<T>;
pub trait Labelled = Shown + Named;

pub trait Named {
    fn name(&self) -> String;
}

#[derive(Clone, Debug, PartialEq)]
struct Crab {
    legs: u8,
}

impl Display for Crab {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        write!(formatter, "crab with {} legs", self.legs)
    }
}

impl Named for Crab {
    fn name(&self) -> String {
        String::from("Ferris")
    }
}

fn shown<T: Shown>(value: T) -> String {
    format!("<{value}>")
}

fn listed_twice<T>(value: &T) -> String
where
    T: Listed,
{
    let copy = value.clone();
    format!("{value:?} {copy:?}")
}

fn total(bytes: impl Bytes) -> u32 {
    bytes.map(u32::from).sum()
}

fn between<T: Comparable<T>>(value: &T, low: &T, high: &T) -> bool {
    value >= low && value < high && value != low
}

fn labelled<T: Labelled>(value: &T) -> String {
    format!("{}: {value}", value.name())
}

fn described(value: &dyn Shown) -> String {
    format!("[{value}]")
}

struct Wrapper<T: Listed> {
    inner: T,
}

impl<T: Listed> Wrapper<T> {
    fn copied(&self) -> (T, String) {
        (self.inner.clone(), format!("{:?}", self.inner))
    }
}

pub const NOTHING<T>: Option<T> = None;
pub const DOUBLE_WIDTH<T: Width>: u32 = T::BITS * 2;
pub const EMPTY<T>: Vec<T> = Vec::new();
pub const FILLED<const N: usize>: [u8; N] = [7; N];
pub const PAIRED<T: Copy, const N: usize>: (Option<T>, usize) = (None, N * 2);

pub trait Width {
    const BITS: u32;
}

impl Width for u8 {
    const BITS: u32 = 8;
}

impl Width for (u8, u32) {
    const BITS: u32 = 40;
}

fn widest<T: Width, U: Width>() -> u32 {
    DOUBLE_WIDTH::<T>.max(DOUBLE_WIDTH::<U>)
}

fn filled_sum<const N: usize>() -> u32 {
    FILLED::<N>.iter().map(|byte| u32::from(*byte)).sum()
}

pub type Block<const N: usize> = [u8; N];
pub type Grid<T, const W: usize, const H: usize> = [[T; W]; H];

fn block_total<const N: usize>(block: Block<N>) -> u32 {
    block.iter().map(|byte| u32::from(*byte)).sum()
}

fn grid_corners(grid: &Grid<char, 3, 2>) -> String {
    format!("{}{}", grid[0][0], grid[1][2])
}

pub trait Sized2<const N: usize> {
    fn size(&self) -> usize {
        N
    }

    fn doubled(&self) -> usize {
        self.size() * 2
    }
}

pub trait Scaled<const FACTOR: u32>: Debug {
    fn scale(&self, value: u32) -> u32 {
        value * FACTOR
    }
}

#[derive(Debug)]
struct Small;

#[derive(Debug)]
struct Large(u8);

impl Sized2<4> for Small {}

impl Sized2<16> for Large {
    fn size(&self) -> usize {
        16 + usize::from(self.0)
    }
}

impl Sized2<1> for Large {}
impl Scaled<3> for Small {}
impl<const F: u32> Scaled<F> for Large {}

fn sized_four<T: Sized2<4>>(value: &T) -> usize {
    value.doubled()
}

fn scaled_by<const F: u32, T: Scaled<F>>(value: &T, by: u32) -> String {
    format!("{value:?} {}", value.scale(by))
}

fn object_size(value: &dyn Sized2<16>) -> usize {
    value.size()
}

fn items() {
    let crab = Crab { legs: 8 };
    println!(
        "{} {} {} {}",
        shown(5),
        shown(&crab),
        listed_twice(&vec![1, 2]),
        total(vec![1u8, 2, 250].into_iter())
    );
    println!(
        "{} {} {} {}",
        between(&5, &1, &9),
        between(&1, &1, &9),
        between(&"m", &"a", &"z"),
        labelled(&crab)
    );
    println!("{} {}", described(&3.5), described(&crab));
    let (copy, text) = Wrapper { inner: crab }.copied();
    println!("{copy} {text}");
    let nothing: Option<String> = NOTHING;
    let mut first = EMPTY::<u8>;
    let second = EMPTY::<u8>;
    first.push(1);
    println!("{nothing:?} {:?} {first:?} {second:?}", NOTHING::<u8>);
    println!(
        "{} {} {}",
        DOUBLE_WIDTH::<u8>,
        DOUBLE_WIDTH::<(u8, u32)>,
        widest::<u8, (u8, u32)>()
    );
    println!(
        "{:?} {} {:?} {:?}",
        FILLED::<3>,
        filled_sum::<5>(),
        PAIRED::<char, 4>,
        PAIRED::<bool, 0>
    );
    let (header, body): (Block<2>, Block<4>) = ([1, 2], [3, 4, 5, 6]);
    println!(
        "{} {} {} {}",
        block_total(header),
        block_total(body),
        block_total::<0>([]),
        grid_corners(&[['a', 'b', 'c'], ['d', 'e', 'f']])
    );
    let large = Large(2);
    println!(
        "{} {} {} {}",
        Small.size(),
        sized_four(&Small),
        Sized2::<16>::size(&large),
        Sized2::<1>::doubled(&large)
    );
    println!(
        "{} {} {} {}",
        Small.scale(5),
        scaled_by::<7, _>(&large, 2),
        scaled_by::<3, _>(&Small, 1),
        object_size(&large)
    );
}

pub fn main() {
    options();
    items();
    basics::basics();
    basics::more_basics();
}

pub fn panic_case_unwrap_none_of_a_parameter() {
    let absent: Option<Option<i32>> = None;
    println!("{:?}", unwrap_it(absent));
}

pub fn panic_case_expect_none_of_a_parameter() {
    println!("{}", expect_it(None::<&str>));
}
