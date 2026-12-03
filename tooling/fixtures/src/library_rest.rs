//! Functions of the standard library each called as a program would: unwrapping and counting shared
//! values, borrowing a cell that may be borrowed, inspecting and combining options and results,
//! trimming and splitting text by ASCII, making hashers, filling, rotating and splitting slices,
//! copying within a slice and reaching into one and a `str` unchecked, a byte's ASCII escape, what
//! a slice's iterator has left, and a `char` made unchecked.

use std::cell::RefCell;
use std::hash::{BuildHasherDefault, DefaultHasher, RandomState};
use std::ops::Bound;
use std::rc::Rc;
use std::sync::Arc;

fn shared() {
    let first = Rc::new(String::from("rc"));
    let second = Rc::clone(&first);
    println!(
        "{:?}",
        Rc::try_unwrap(first).map_err(|kept| Rc::strong_count(&kept))
    );
    println!("{:?}", Rc::try_unwrap(second));
    println!("{:?}", Arc::try_unwrap(Arc::new(5u8)));
    let never: std::sync::Weak<u8> = std::sync::Weak::new();
    println!("{:?}", never.upgrade());
    let held = Rc::new(1u8);
    let weak = Rc::downgrade(&held);
    let again = Rc::downgrade(&held);
    println!("{} {}", weak.strong_count(), weak.weak_count());
    drop(held);
    println!("{} {}", weak.strong_count(), again.weak_count());
}

fn cells() {
    let cell = RefCell::new(1u8);
    {
        let held = cell.borrow_mut();
        println!(
            "{} {}",
            cell.try_borrow().is_err(),
            cell.try_borrow_mut().is_err()
        );
        drop(held);
    }
    println!("{:?}", cell.try_borrow().map(|value| *value));
    println!(
        "{:?}",
        cell.try_borrow_mut().map(|mut value| {
            *value += 1;
            *value
        })
    );
    let other = RefCell::new(9u8);
    cell.swap(&other);
    println!("{} {}", cell.borrow(), other.borrow());
}

#[expect(
    clippy::unnecessary_literal_unwrap,
    reason = "the fixture unwraps an option it made unchecked, as `unwrap_unchecked` is called"
)]
fn options_and_results() {
    let some = Some(4u8);
    // SAFETY: `some` holds a value.
    println!("{}", unsafe { some.unwrap_unchecked() });
    println!("{:?}", some.inspect(|value| println!("saw {value}")));
    println!("{:?} {:?}", some.and(Some("b")), None::<u8>.and(Some("b")));
    let ok: Result<u8, String> = Ok(3);
    let err: Result<u8, String> = Err(String::from("no"));
    println!(
        "{} {}",
        ok.clone().is_ok_and(|value| value > 2),
        err.clone().is_err_and(|error| error.len() == 2)
    );
    println!(
        "{} {}",
        ok.clone().map_or(0, |value| value * 2),
        err.clone().map_or(0, |value| value * 2)
    );
    let length = |error: String| u8::try_from(error.len()).unwrap_or(u8::MAX);
    println!(
        "{} {}",
        ok.clone().map_or_else(length, |value| value + 1),
        err.clone().map_or_else(length, |value| value + 1)
    );
    println!(
        "{:?}",
        ok.clone()
            .inspect(|value| println!("ok {value}"))
            .inspect_err(|error| println!("err {error}"))
    );
    println!(
        "{:?}",
        err.clone().inspect_err(|error| println!("err {error}"))
    );
    println!(
        "{:?} {:?}",
        ok.clone().and(Ok::<&str, String>("x")),
        err.clone().or(Ok::<u8, u8>(1))
    );
    // SAFETY: `ok` holds a value and `err` an error.
    println!("{} {}", unsafe { ok.clone().unwrap_unchecked() }, unsafe {
        err.clone().unwrap_err_unchecked()
    });
    let nested: Result<Result<u8, String>, String> = Ok(Ok(2));
    println!("{:?}", nested.flatten());
}

fn text() {
    println!(
        "{:?}",
        " a  b\tc ".split_ascii_whitespace().collect::<Vec<&str>>()
    );
    println!(
        "{:?} {:?} {:?}",
        "  x  ".trim_ascii(),
        "  x  ".trim_ascii_start(),
        "  x  ".trim_ascii_end()
    );
    println!(
        "{:?} {:?}",
        "[x]".strip_circumfix("[", "]"),
        "x]".strip_circumfix("[", "]")
    );
    println!(
        "{:?} {:?}",
        "pre-x".trim_prefix("pre-"),
        "x.rs".trim_suffix(".rs")
    );
    let word = "héllo";
    println!(
        "{} {}",
        word.floor_char_boundary(2),
        word.ceil_char_boundary(2)
    );
    println!("{}", '\n'.escape_debug().collect::<String>());
}

fn hashers() {
    let _state = RandomState::new();
    let _default: BuildHasherDefault<DefaultHasher> = BuildHasherDefault::new();
    println!("hashers");
}

fn slices() {
    let mut target = [0u8; 3];
    target.copy_from_slice(&[1, 2, 3]);
    println!("{target:?}");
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
    let from: Vec<u8> = Vec::from([4, 5]);
    println!("{from:?} {}", [1, 2, 3].len());
    let mut left = vec![1];
    let mut right = vec![2, 3];
    left.append(&mut right);
    println!("{left:?} {right:?} {:?} {:?}", left.first(), left.last());
    let mut counter = 0;
    let mut filled = [0; 4];
    filled.fill_with(|| {
        counter += 1;
        counter
    });
    println!("{filled:?}");
    let mut rotated = [1, 2, 3, 4];
    rotated.rotate_right(1);
    println!(
        "{rotated:?} {:?} {:?}",
        rotated.split_first(),
        rotated.split_last()
    );
}

/// A value whose destructor says it ran.
struct Loud(&'static str);

impl Drop for Loud {
    fn drop(&mut self) {
        println!("drop {}", self.0);
    }
}

struct MaybePanics {
    name: &'static str,
    panics: bool,
}

impl MaybePanics {
    fn quiet(name: &'static str) -> Self {
        Self {
            name,
            panics: false,
        }
    }

    fn panicking(name: &'static str) -> Self {
        Self { name, panics: true }
    }
}

impl Drop for MaybePanics {
    fn drop(&mut self) {
        println!("drop {}", self.name);
        if self.panics {
            panic!("drop {} panics", self.name);
        }
    }
}

fn held(value: MaybePanics) -> Option<MaybePanics> {
    Some(value)
}

fn succeeded(value: MaybePanics) -> Result<MaybePanics, MaybePanics> {
    Ok(value)
}

fn failed(error: MaybePanics) -> Result<MaybePanics, MaybePanics> {
    Err(error)
}

fn named(result: Result<Loud, Loud>) -> Result<&'static str, &'static str> {
    result.map(|loud| loud.0).map_err(|loud| loud.0)
}

#[expect(
    clippy::map_or_identity,
    reason = "the fixture maps to the value itself so `map_or` drops its fallback after the closure"
)]
fn dropping() {
    println!(
        "{:?}",
        Some(Loud("a")).and(Some(Loud("b"))).map(|loud| loud.0)
    );
    println!("{:?}", None::<Loud>.and(Some(Loud("c"))).map(|loud| loud.0));
    let ok: Result<Loud, Loud> = Ok(Loud("ok"));
    println!("{:?}", named(ok.and(Ok(Loud("and")))));
    let err: Result<Loud, Loud> = Err(Loud("err"));
    println!("{:?}", named(err.and(Ok(Loud("lost")))));
    let ok: Result<Loud, Loud> = Ok(Loud("kept"));
    println!("{:?}", named(ok.or(Err(Loud("unused")))));
    let err: Result<Loud, Loud> = Err(Loud("first"));
    println!("{:?}", named(err.or(Ok(Loud("second")))));
    let ok: Result<Loud, Loud> = Ok(Loud("mapped"));
    println!("{}", ok.map_or(Loud("fallback"), |loud| loud).0);
    let err: Result<Loud, Loud> = Err(Loud("failed"));
    println!("{}", err.map_or(Loud("fallen back"), |loud| loud).0);
    let err: Result<Loud, Loud> = Err(Loud("tested"));
    println!("{}", err.is_ok_and(|loud| loud.0.is_empty()));
    let ok: Result<Loud, Loud> = Ok(Loud("checked"));
    println!("{}", ok.is_err_and(|loud| loud.0.is_empty()));
    let mut louds = [Loud("x"), Loud("y")];
    let mut made = 0;
    louds.fill_with(|| {
        made += 1;
        if made == 1 { Loud("p") } else { Loud("q") }
    });
    println!("filled {} {}", louds[0].0, louds[1].0);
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

pub fn main() {
    dropping();
    shared();
    cells();
    options_and_results();
    text();
    hashers();
    slices();
    escapes_and_views();
}

pub fn panic_case_option_and_drop_panics() {
    let first = held(MaybePanics::panicking("option and first"));
    let second = held(MaybePanics::quiet("option and second while unwinding"));
    let _ = first.and(second);
}

pub fn panic_case_result_and_value_drop_panics() {
    let first = succeeded(MaybePanics::panicking("result and value"));
    let second = succeeded(MaybePanics::quiet("result and second while unwinding"));
    let _ = first.and(second);
}

pub fn panic_case_result_and_other_drop_panics() {
    let first = failed(MaybePanics::quiet("result and error while unwinding"));
    let second = succeeded(MaybePanics::panicking("result and unused other"));
    let _ = first.and(second);
}

pub fn panic_case_result_or_other_drop_panics() {
    let first = succeeded(MaybePanics::quiet("result or value while unwinding"));
    let second = failed(MaybePanics::panicking("result or unused other"));
    let _ = first.or(second);
}

pub fn panic_case_result_or_error_drop_panics() {
    let first = failed(MaybePanics::panicking("result or error"));
    let second = succeeded(MaybePanics::quiet("result or second while unwinding"));
    let _ = first.or(second);
}

pub fn panic_case_result_map_or_fallback_drop_panics() {
    let first = succeeded(MaybePanics::quiet("result map input"));
    let _ = first.map_or(MaybePanics::panicking("result map fallback"), |input| {
        println!("mapping {}", input.name);
        drop(input);
        MaybePanics::quiet("result mapped output while unwinding")
    });
}

pub fn panic_case_result_is_ok_and_drop_panics() {
    let value = failed(MaybePanics::panicking("is_ok_and error"));
    let _ = value.is_ok_and(|_| true);
}

pub fn panic_case_result_is_err_and_drop_panics() {
    let value = succeeded(MaybePanics::panicking("is_err_and value"));
    let _ = value.is_err_and(|_| true);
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
        MaybePanics::quiet("fill old first"),
        MaybePanics::quiet("fill old second"),
    ];
    let mut made = 0_u8;
    values.fill_with(|| {
        made = made.saturating_add(1);
        if made == 2 {
            panic!("fill maker panics");
        }
        MaybePanics::quiet("fill new first")
    });
}
