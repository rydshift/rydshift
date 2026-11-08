//! Covers: fixtures::option_types, fixtures::result_types, fixtures::option_result,
//! fixtures::option_result_rest, fixtures::issue_patterns.
//! `Option` and `Result` as values: matched with what they hold moved out, nested, in tuples and
//! with guards on the error; every combinator, over a number, a `String` and a `Vec`, and what
//! each leaves behind; borrowing views (`as_ref`, `as_mut`, `as_deref` through a crate's
//! `DerefMut`, a pin and a `Cow`, `iter_mut`); collecting into either; ordering, hashing a
//! one-tuple, `transpose`; and the panics of unwrapping the wrong side.

use std::borrow::Cow;
use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};
use std::ops::{Deref, DerefMut};
use std::pin::Pin;

struct User {
    name: String,
    age: i32,
}

struct Wrapped(i32);

impl Deref for Wrapped {
    type Target = i32;

    fn deref(&self) -> &i32 {
        &self.0
    }
}

impl DerefMut for Wrapped {
    fn deref_mut(&mut self) -> &mut i32 {
        &mut self.0
    }
}

fn bump_dereferenced<T: DerefMut<Target = i32>>(value: &mut Option<T>) {
    if let Some(inner) = value.as_deref_mut() {
        *inner += 1;
    }
}

fn hashed<T: Hash>(value: &T) -> u64 {
    let mut state = DefaultHasher::new();
    value.hash(&mut state);
    state.finish()
}

fn parse(text: &str) -> Result<i32, String> {
    text.parse::<i32>()
        .map_err(|error| format!("{text}: {error}"))
}

fn both(first: Option<i32>, second: Option<String>) -> String {
    match (first, second) {
        (Some(number), Some(text)) => format!("both {number} {text}"),
        (Some(number), None) => format!("first {number}"),
        (None, Some(text)) => format!("second {text}"),
        (None, None) => "neither".to_owned(),
    }
}

fn graded(result: Result<Result<i32, String>, String>) -> String {
    match result {
        Ok(Ok(number)) if number > 100 => "large".to_owned(),
        Ok(Ok(number)) => format!("number {number}"),
        Ok(Err(inner)) => format!("inner {inner}"),
        Err(error) if error.contains("critical") => "critical".to_owned(),
        Err(error) => format!("outer {error}"),
    }
}

fn user(result: Result<Option<User>, (i32, String)>) -> String {
    match result {
        Ok(Some(User { name, age })) => format!("user {name} {age}"),
        Ok(None) => "nobody".to_owned(),
        Err((code, text)) => format!("error {code} {text}"),
    }
}

fn take_like(held: &mut Option<i32>) -> Option<i32> {
    match held {
        Some(_) => {
            let value = *held;
            *held = None;
            value
        }
        None => None,
    }
}

fn all_positive(values: Vec<i32>) -> Result<i32, String> {
    for value in &values {
        if *value < 0 {
            return Err(format!("negative {value}"));
        }
    }
    Ok(values.iter().sum())
}

fn matched() {
    println!(
        "{} {} {} {}",
        both(Some(1), Some("two".to_owned())),
        both(Some(1), None),
        both(None, Some("two".to_owned())),
        both(None, None)
    );
    for result in [
        Ok(Ok(150)),
        Ok(Ok(5)),
        Ok(Err("inner".to_owned())),
        Err("critical stop".to_owned()),
        Err("bad".to_owned()),
    ] {
        print!("{} | ", graded(result));
    }
    println!();
    println!(
        "{} {} {}",
        user(Ok(Some(User {
            name: "Ada".to_owned(),
            age: 30
        }))),
        user(Ok(None)),
        user(Err((7, "lost".to_owned())))
    );
    let mut held = Some(9);
    println!(
        "{:?} {held:?} {:?}",
        take_like(&mut held),
        take_like(&mut held)
    );
    println!(
        "{:?} {:?} {:?}",
        all_positive(vec![1, 2, 3]),
        all_positive(vec![1, -2, 3]),
        all_positive(Vec::new())
    );
    println!(
        "{:?} {:?} {:?} {:?}",
        Some(None::<i32>),
        None::<Option<i32>>,
        Some(()),
        Ok::<Option<Result<i32, &str>>, &str>(Some(Err("inner")))
    );
}

fn numbers() {
    let some = "2".parse::<i32>().ok();
    let none: Option<i32> = std::hint::black_box(None);
    println!(
        "{:?} {:?} {:?} {:?}",
        some.map(|value| value * 3),
        some.and_then(|value| if value > 1 { Some(value * 10) } else { None }),
        none.or_else(|| some.map(|value| value + 7)),
        some.filter(|value| *value > 5)
    );
    println!(
        "{} {} {} {}",
        none.unwrap_or(7),
        none.unwrap_or_else(|| std::hint::black_box(8)),
        none.unwrap_or_default(),
        some.map_or(0, |value| value * 3)
    );
    println!(
        "{} {:?} {:?} {:?}",
        none.map_or_else(|| -1, |value| value * 3),
        some.ok_or("missing"),
        none.ok_or_else(|| "missing".to_uppercase()),
        some.as_ref()
    );
    println!(
        "{:?} {:?} {:?} {:?}",
        some.zip(Some('a')),
        some.zip(none),
        some.xor(none),
        some.xor(Some(5))
    );
    println!(
        "{:?} {:?} {:?} {}",
        Some(Some(3)).flatten(),
        Some(None::<i32>).flatten(),
        None::<Option<i32>>.flatten(),
        some.is_some_and(|value| value > 1)
    );
    println!(
        "{} {} {} {}",
        some.is_some(),
        none.is_none(),
        None < Some(0),
        Some(2) > Some(1)
    );
    let mut slot: Option<i32> = None;
    *slot.get_or_insert_with(|| some.unwrap_or(0) * 2) += 1;
    let before = slot;
    let replaced = slot.replace(7);
    println!("{before:?} {replaced:?} {slot:?}");
    if let Some(number) = slot.as_mut() {
        *number += 2;
    }
    let taken = slot.take();
    println!("{taken:?} {slot:?}");
    let inserted = *slot.insert(3);
    println!("{inserted} {slot:?}");
}

fn owned() {
    for value in [Some("rust".to_owned()), None] {
        println!(
            "{:?} {:?} {:?} {:?} {:?}",
            value.clone().map(|text| text.to_uppercase()),
            value
                .clone()
                .and_then(|text| text.strip_prefix('r').map(str::to_owned)),
            value.clone().filter(|text| text.len() == 4),
            value
                .clone()
                .unwrap_or_else(|| std::hint::black_box("fallback".to_owned())),
            value.as_ref().ok_or_else(|| "missing".to_owned()),
        );
    }
    for value in [Some(vec![1, 2]), None] {
        println!(
            "{:?} {:?} {:?} {:?}",
            value.clone().map(|items| items.len()),
            value.clone().and_then(|items| items.first().copied()),
            value.as_ref(),
            value.clone().unwrap_or_default()
        );
    }
    let mut text = Some("rust".to_owned());
    println!(
        "{:?} {text:?} {:?}",
        text.take(),
        std::hint::black_box(None::<String>).unwrap_or_default()
    );
    let mut vectors = Some(vec![1]);
    vectors.get_or_insert(vec![9]).push(2);
    for vector in vectors.iter_mut() {
        vector.push(3);
    }
    println!("{vectors:?}");
    vectors.insert(vec![7]).push(8);
    let mut wrapped = Some(Wrapped(4));
    if let Some(inner) = wrapped.as_deref_mut() {
        *inner += 2;
    }
    bump_dereferenced(&mut wrapped);
    let pinned = Some(Pin::new(Box::new(9)));
    let cow: Option<Cow<'_, [u8]>> = Some(Cow::Owned(vec![10, 11]));
    println!(
        "{vectors:?} {:?} {:?} {:?}",
        wrapped.as_deref(),
        pinned.as_deref(),
        cow.as_deref()
    );
}

fn results() {
    let good = parse("12");
    let bad = parse("x1");
    println!(
        "{:?} {:?} {} {}",
        good.as_ref().ok(),
        bad.as_ref().err(),
        good.is_ok(),
        bad.is_err()
    );
    println!(
        "{:?} {:?}",
        good.clone()
            .and_then(|value| parse(&(value * 2).to_string())),
        bad.clone().or_else(|_| parse("0"))
    );
    println!(
        "{} {} {:?}",
        bad.clone().unwrap_or_default(),
        good.clone().unwrap_or(5),
        good.iter().chain(bad.iter()).collect::<Vec<_>>()
    );
    for value in [Ok(2), Ok(-2), Err("bad")] {
        let piped = value
            .map(|number| number + 1)
            .map_err(|error| format!("error:{error}"))
            .and_then(|number| {
                if number > 0 {
                    Ok(number * 2)
                } else {
                    Err("nonpositive".to_owned())
                }
            });
        print!("{piped:?} ");
    }
    println!(
        "{:?}",
        Err::<i32, &str>("bad")
            .or_else(|error| Ok::<i32, &str>(i32::try_from(error.len()).unwrap_or(-1)))
    );
    let collected: Result<Vec<i32>, String> =
        ["1", "2", "3"].iter().map(|text| parse(text)).collect();
    let failed: Result<Vec<i32>, String> = ["1", "q", "z"].iter().map(|text| parse(text)).collect();
    let options: Option<Vec<i32>> = [Some(1), None].into_iter().collect();
    let present: Option<Vec<i32>> = [Some(1), Some(2)].into_iter().collect();
    println!(
        "{collected:?} {failed:?} {options:?} {present:?} {:?}",
        Some(Ok::<i32, String>(3)).transpose()
    );
    println!(
        "{:?} {:?}",
        Ok::<i32, i32>(2).partial_cmp(&Err(0)),
        Ord::cmp(&Err::<i32, i32>(4), &Err(3))
    );
    let single = (5_u32,);
    println!(
        "{:?} {:?} {}",
        single.partial_cmp(&(6,)),
        Ord::cmp(&single, &(4,)),
        hashed(&single)
    );
    let mut result: Result<Vec<u8>, Vec<u8>> = Ok(vec![1]);
    if let Ok(vector) = result.as_mut() {
        vector.push(2);
    }
    for vector in result.iter_mut() {
        vector.push(3);
    }
    let mut err_object: Result<u8, Vec<u8>> = Err(vec![6]);
    if let Err(vector) = err_object.as_mut() {
        vector.push(7);
    }
    println!("{result:?} {err_object:?}");
}

pub fn main() {
    matched();
    numbers();
    owned();
    results();
}

pub fn panic_case_unwrap_none() {
    let value: Option<i32> = std::hint::black_box(None);
    println!("{}", value.unwrap());
}

pub fn panic_case_unwrap_on_err() {
    let value: Result<i32, &str> = std::hint::black_box(Err("boom"));
    println!("{}", value.unwrap());
}

pub fn panic_case_expect_err() {
    let value = parse("3");
    let _ = value.expect_err("wanted an error");
}

pub fn panic_case_unwrap_err() {
    let value = parse("4");
    let _ = value.unwrap_err();
}
