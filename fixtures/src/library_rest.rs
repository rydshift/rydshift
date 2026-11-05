//! Functions of the standard library each called as a program would: unwrapping and counting
//! shared values, borrowing a cell that may be borrowed, inspecting and combining options and
//! results, trimming and splitting text by ASCII, making hashers, and filling, rotating and
//! splitting slices.

use std::cell::RefCell;
use std::hash::{BuildHasherDefault, DefaultHasher, RandomState};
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

pub fn main() {
    dropping();
    shared();
    cells();
    options_and_results();
    text();
    hashers();
    slices();
}
