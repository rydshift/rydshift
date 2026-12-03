//! Covers: fixtures::library_api, fixtures::library_rest.
//! What a binary reaches in its package's library (the `uses_library` binary), and standard
//! functions called as a program would: unwrapping and counting shared values, borrowing a cell
//! that may be borrowed, inspecting and combining options and results and dropping what they
//! discard, trimming and splitting text by ASCII, making hashers, filling, rotating and splitting
//! slices, a fill whose maker panics included, copying within a slice and reaching into one and a
//! `str` unchecked, a byte's ASCII escape, what a slice's iterator has left, and a `char` made
//! unchecked.

use crate::kit::{Brittle, Loud};
use std::cell::RefCell;
use std::fmt;
use std::hash::{BuildHasherDefault, DefaultHasher, RandomState};
use std::ops::Bound;
use std::rc::Rc;
use std::sync::{Arc, Mutex};

pub const LIMIT: u32 = 3;

pub static GREETINGS: [&str; 2] = ["hello", "goodbye"];

pub static VISITS: Mutex<u32> = Mutex::new(0);

#[derive(Clone, Debug, PartialEq)]
pub struct Point {
    pub x: i32,
    pub y: i32,
}

impl Point {
    pub fn new(x: i32, y: i32) -> Self {
        Point { x, y }
    }

    pub fn manhattan(&self) -> i32 {
        self.x.abs() + self.y.abs()
    }
}

impl fmt::Display for Point {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "({}, {})", self.x, self.y)
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Shape {
    Circle { radius: u32 },
    Square(u32),
    Empty,
}

pub trait Area {
    fn area(&self) -> u32;

    fn describe(&self) -> String {
        format!("an area of {}", self.area())
    }
}

impl Area for Shape {
    fn area(&self) -> u32 {
        match self {
            Shape::Circle { radius } => 3 * radius * radius,
            Shape::Square(side) => side * side,
            Shape::Empty => 0,
        }
    }
}

pub fn total_area<T: Area>(items: &[T]) -> u32 {
    items.iter().map(Area::area).sum()
}

pub struct Logger {
    pub name: String,
}

impl Drop for Logger {
    fn drop(&mut self) {
        println!("logger {} closed", self.name);
    }
}

pub fn open(name: &str) -> Logger {
    println!("logger {name} opened");
    Logger {
        name: name.to_owned(),
    }
}

pub fn clamp_to_limit(value: u32) -> u32 {
    value.min(LIMIT)
}

pub fn visit() -> u32 {
    let mut visits = VISITS
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    *visits += 1;
    *visits
}

pub trait Producer {
    type Output;

    fn produce(&self) -> Self::Output;
}

pub fn produce_all<T: Producer>(items: &[T]) -> Vec<T::Output> {
    items.iter().map(Producer::produce).collect()
}

pub fn apply_twice<F: Fn(u32) -> u32>(function: F, value: u32) -> u32 {
    function(function(value))
}

pub struct Countdown {
    pub from: u32,
}

impl Iterator for Countdown {
    type Item = u32;

    fn next(&mut self) -> Option<u32> {
        if self.from == 0 {
            return None;
        }
        self.from -= 1;
        Some(self.from)
    }
}

fn shared_and_cells() {
    let first = Rc::new(String::from("rc"));
    let second = Rc::clone(&first);
    println!(
        "{:?} {:?} {:?}",
        Rc::try_unwrap(first).map_err(|kept| Rc::strong_count(&kept)),
        Rc::try_unwrap(second),
        Arc::try_unwrap(Arc::new(5_u8))
    );
    let never: std::sync::Weak<u8> = std::sync::Weak::new();
    let held = Rc::new(1_u8);
    let weak = Rc::downgrade(&held);
    let again = Rc::downgrade(&held);
    println!(
        "{:?} {} {}",
        never.upgrade(),
        weak.strong_count(),
        weak.weak_count()
    );
    drop(held);
    println!("{} {}", weak.strong_count(), again.weak_count());
    let cell = RefCell::new(1_u8);
    {
        let _held = cell.borrow_mut();
        println!(
            "{} {}",
            cell.try_borrow().is_err(),
            cell.try_borrow_mut().is_err()
        );
    }
    let mapped = cell.try_borrow_mut().map(|mut value| {
        *value += 1;
        *value
    });
    let other = RefCell::new(9_u8);
    cell.swap(&other);
    println!(
        "{:?} {:?} {} {}",
        cell.try_borrow().map(|value| *value),
        mapped,
        cell.borrow(),
        other.borrow()
    );
}

#[expect(
    clippy::unnecessary_literal_unwrap,
    reason = "an option known to hold a value is unwrapped unchecked"
)]
fn options_and_results() {
    let some = Some(4_u8);
    // SAFETY: `some` holds a value.
    println!(
        "{} {:?}",
        unsafe { some.unwrap_unchecked() },
        some.inspect(|value| println!("saw {value}"))
    );
    println!("{:?} {:?}", some.and(Some("b")), None::<u8>.and(Some("b")));
    let ok: Result<u8, String> = Ok(3);
    let err: Result<u8, String> = Err(String::from("no"));
    let length = |error: String| u8::try_from(error.len()).unwrap_or(u8::MAX);
    println!(
        "{} {} {} {}",
        ok.clone().is_ok_and(|value| value > 2),
        err.clone().is_err_and(|error| error.len() == 2),
        ok.clone().map_or(0, |value| value * 2),
        err.clone().map_or_else(length, |value| value + 1)
    );
    println!(
        "{:?}",
        ok.clone()
            .inspect(|value| println!("ok {value}"))
            .inspect_err(|error| println!("err {error}"))
    );
    println!(
        "{:?} {:?} {:?}",
        err.clone().inspect_err(|error| println!("err {error}")),
        ok.clone().and(Ok::<&str, String>("x")),
        err.clone().or(Ok::<u8, u8>(1))
    );
    // SAFETY: `ok` holds a value and `err` an error.
    let (value, error) = unsafe {
        (
            ok.clone().unwrap_unchecked(),
            err.clone().unwrap_err_unchecked(),
        )
    };
    let nested: Result<Result<u8, String>, String> = Ok(Ok(2));
    println!("{value} {error} {:?}", nested.flatten());
}

fn named(result: Result<Loud, Loud>) -> Result<&'static str, &'static str> {
    result.map(|loud| loud.name()).map_err(|loud| loud.name())
}

#[expect(
    clippy::map_or_identity,
    reason = "mapping to the value itself shows `map_or` dropping its fallback after the closure"
)]
fn dropping() {
    println!(
        "{:?} {:?}",
        Some(Loud("a")).and(Some(Loud("b"))).map(|loud| loud.name()),
        None::<Loud>.and(Some(Loud("c"))).map(|loud| loud.name())
    );
    println!(
        "{:?}",
        named(Ok::<Loud, Loud>(Loud("ok")).and(Ok(Loud("and"))))
    );
    println!(
        "{:?}",
        named(Err::<Loud, Loud>(Loud("err")).and(Ok(Loud("lost"))))
    );
    println!(
        "{:?}",
        named(Ok::<Loud, Loud>(Loud("kept")).or(Err(Loud("unused"))))
    );
    println!(
        "{:?}",
        named(Err::<Loud, Loud>(Loud("first")).or(Ok(Loud("second"))))
    );
    println!(
        "{}",
        Ok::<Loud, Loud>(Loud("mapped"))
            .map_or(Loud("fallback"), |loud| loud)
            .name()
    );
    println!(
        "{}",
        Err::<Loud, Loud>(Loud("failed"))
            .map_or(Loud("fallen back"), |loud| loud)
            .name()
    );
    println!(
        "{}",
        Err::<Loud, Loud>(Loud("tested")).is_ok_and(|loud| loud.name().is_empty())
    );
    println!(
        "{}",
        Ok::<Loud, Loud>(Loud("checked")).is_err_and(|loud| loud.name().is_empty())
    );
    let mut louds = [Loud("x"), Loud("y")];
    let mut made = 0;
    louds.fill_with(|| {
        made += 1;
        if made == 1 { Loud("p") } else { Loud("q") }
    });
    println!("filled {} {}", louds[0].name(), louds[1].name());
}

fn text_and_slices() {
    println!(
        "{:?} {:?} {:?} {:?}",
        " a  b\tc ".split_ascii_whitespace().collect::<Vec<&str>>(),
        "  x  ".trim_ascii(),
        "  x  ".trim_ascii_start(),
        "  x  ".trim_ascii_end()
    );
    println!(
        "{:?} {:?} {:?} {:?}",
        "[x]".strip_circumfix("[", "]"),
        "x]".strip_circumfix("[", "]"),
        "pre-x".trim_prefix("pre-"),
        "x.rs".trim_suffix(".rs")
    );
    println!(
        "{} {} {}",
        "héllo".floor_char_boundary(2),
        "héllo".ceil_char_boundary(2),
        '\n'.escape_debug().collect::<String>()
    );
    let _state = RandomState::new();
    let _default: BuildHasherDefault<DefaultHasher> = BuildHasherDefault::new();
    let mut target = [0_u8; 3];
    target.copy_from_slice(&[1, 2, 3]);
    let mut moved = [1, 2, 3, 4, 5];
    moved.copy_within(1..4, 0);
    println!("{moved:?}");
    moved.copy_within(..2, 3);
    println!("{moved:?}");
    let mut overlapping = vec![1, 2, 3, 4, 5, 6];
    overlapping.copy_within(0..=2, 2);
    println!("{overlapping:?}");
    overlapping[1..].copy_within(3.., 0);
    println!("{overlapping:?}");
    overlapping.copy_within((Bound::Excluded(0), Bound::Included(2)), 4);
    println!("{overlapping:?}");
    // SAFETY: the index and the range are in the array.
    let (third, middle) = unsafe { (*moved.get_unchecked(2), moved.get_unchecked(1..3)) };
    println!("{third} {middle:?}");
    // SAFETY: the vector has a first element.
    unsafe { *overlapping.get_unchecked_mut(0) = 9 };
    println!("{overlapping:?}");
    let text = "añb✓c";
    // SAFETY: each range ends on a character boundary of the text.
    let (head, tail, whole) = unsafe {
        (
            text.get_unchecked(..3),
            text.get_unchecked(3..),
            text.get_unchecked(..),
        )
    };
    println!("{head} {tail} {whole}");
    let mut left = vec![1];
    let mut right = vec![2, 3];
    left.append(&mut right);
    println!(
        "{target:?} {:?} {left:?} {right:?} {:?} {:?}",
        Vec::from([4_u8, 5]),
        left.first(),
        left.last()
    );
    let mut counter = 0;
    let mut filled = [0; 4];
    filled.fill_with(|| {
        counter += 1;
        counter
    });
    let mut rotated = [1, 2, 3, 4];
    rotated.rotate_right(1);
    println!(
        "{filled:?} {rotated:?} {:?} {:?}",
        rotated.split_first(),
        rotated.split_last()
    );
}

pub fn main() {
    let point = Point::new(3, -4);
    println!(
        "{point} is {} away {}",
        point.manhattan(),
        total_area(&[Shape::Square(2), Shape::Circle { radius: 1 }])
    );
    let _logger = open("library");
    println!(
        "{} {} {} {} {:?}",
        clamp_to_limit(9),
        GREETINGS[0],
        visit(),
        apply_twice(|value| value * 3, 2),
        Countdown { from: 3 }.collect::<Vec<_>>()
    );
    dropping();
    shared_and_cells();
    options_and_results();
    text_and_slices();
    escapes_and_views();
}

fn escapes_and_views() {
    let mut escape = std::ascii::escape_default(b'\n');
    println!(
        "{escape} [{escape:>6}] {escape:?} {} {:?}",
        escape.len(),
        escape.next()
    );
    println!("{escape} {:?} {:?}", escape.next_back(), escape.next());
    let tab = std::ascii::escape_default(b'\t');
    println!(
        "{:?} {}",
        tab.clone().collect::<Vec<u8>>(),
        tab.rev().count()
    );
    let bytes: Vec<u8> = 0x7f_u8.escape_ascii().collect();
    println!(
        "{bytes:?} [{}] [{}]",
        b'"'.escape_ascii(),
        b'a'.escape_ascii()
    );
    let values = [1, 2, 3, 4];
    let mut iter = values.iter();
    println!("{:?}", iter.next());
    println!("{:?}", iter.as_slice());
    println!("{:?}", iter.next_back());
    println!("{:?} {}", iter.as_slice(), iter.as_slice().len());
    // SAFETY: each is a `char`.
    let decoded = unsafe {
        [
            char::from_u32_unchecked(0x41),
            std::char::from_u32_unchecked(0x1_F600),
        ]
    };
    println!("{decoded:?}");
}

fn held(value: Brittle) -> Option<Brittle> {
    Some(value)
}

fn succeeded(value: Brittle) -> Result<Brittle, Brittle> {
    Ok(value)
}

fn failed(error: Brittle) -> Result<Brittle, Brittle> {
    Err(error)
}

pub fn panic_case_option_and_drop_panics() {
    let _ =
        held(Brittle::panicking("option and first")).and(held(Brittle::quiet("option and second")));
}

pub fn panic_case_result_and_value_drop_panics() {
    let _ = succeeded(Brittle::panicking("result and value"))
        .and(succeeded(Brittle::quiet("result and second")));
}

pub fn panic_case_result_and_other_drop_panics() {
    let _ = failed(Brittle::quiet("result and error"))
        .and(succeeded(Brittle::panicking("result and unused other")));
}

pub fn panic_case_result_or_other_drop_panics() {
    let _ = succeeded(Brittle::quiet("result or value"))
        .or(failed(Brittle::panicking("result or unused other")));
}

pub fn panic_case_result_or_error_drop_panics() {
    let _ = failed(Brittle::panicking("result or error"))
        .or(succeeded(Brittle::quiet("result or second")));
}

pub fn panic_case_result_map_or_fallback_drop_panics() {
    let _ = succeeded(Brittle::quiet("result map input")).map_or(
        Brittle::panicking("result map fallback"),
        |input| {
            println!("mapping {}", input.name);
            drop(input);
            Brittle::quiet("result mapped output")
        },
    );
}

pub fn panic_case_result_is_ok_and_drop_panics() {
    let _ = failed(Brittle::panicking("is_ok_and error")).is_ok_and(|_| true);
}

pub fn panic_case_result_is_err_and_drop_panics() {
    let _ = succeeded(Brittle::panicking("is_err_and value")).is_err_and(|_| true);
}

pub fn panic_case_copy_within_from_past_the_end() {
    let mut values = [1, 2, 3];
    values.copy_within(1..5, 0);
    println!("{values:?}");
}

pub fn panic_case_copy_within_to_past_the_end() {
    let mut values = [1, 2, 3];
    values.copy_within(1..3, 2);
    println!("{values:?}");
}

pub fn panic_case_slice_fill_with_panics() {
    let mut values = [
        Brittle::quiet("fill old first"),
        Brittle::quiet("fill old second"),
    ];
    let mut made = 0_u8;
    values.fill_with(|| {
        made = made.saturating_add(1);
        if made == 2 {
            panic!("fill maker panics");
        }
        Brittle::quiet("fill new first")
    });
}
