//! Covers: fixtures::irrefutable_patterns.
//! Patterns Rust proves match every value they are handed: a `let` of `Ok` of a `Result` whose
//! error is `Infallible`, of `Err` of one whose value is `!` and of a variant of an enum whose
//! other holds an empty enum, a `match` that leaves those variants out, nested in an `Option`,
//! the pattern of a parameter, of a closure's and of a `for` loop's item, alternatives that cover
//! every variant, and a tuple of locals declared before they are given their values.

use std::convert::Infallible;

/// An enum no value can be.
enum Empty {}

/// A shape whose second variant holds what no value can be.
enum Shape {
    Circle(u32),
    #[expect(
        dead_code,
        reason = "the variant no value can be is the one the patterns leave out"
    )]
    Impossible(Empty),
}

fn settled(value: u32) -> Result<u32, Infallible> {
    Ok(value)
}

fn failed(message: &str) -> Result<!, String> {
    Err(message.to_owned())
}

/// What an `Option` holds, of which only `None` is refused.
fn nested(value: Option<Result<u32, Infallible>>) -> u32 {
    let Some(Ok(inner)) = value else {
        return 0;
    };
    inner
}

fn lets() {
    let Ok(value) = settled(7);
    println!("ok {value}");
    let Err(message) = failed("broken");
    println!("err {message}");
    let Shape::Circle(radius) = Shape::Circle(3);
    println!("circle {radius}");
    let Ok(_) = settled(1);
    println!("nested {} {}", nested(Some(settled(8))), nested(None));
    let mixed: Result<u8, u8> = Err(4);
    let (Ok(either) | Err(either)) = mixed;
    println!("either {either}");
}

#[expect(
    clippy::infallible_destructuring_match,
    reason = "the fixture matches a variant every other variant of which no value can be"
)]
fn matches() {
    let value = match settled(9) {
        Ok(value) => value,
    };
    println!("matched {value}");
    match Shape::Circle(5) {
        Shape::Circle(radius) => println!("matched circle {radius}"),
    }
    for nested in [Some(settled(2)), None] {
        match nested {
            Some(Ok(value)) => println!("some {value}"),
            None => println!("none"),
        }
    }
}

fn unwrapped(Ok(value): Result<u32, Infallible>) -> u32 {
    value
}

fn parameters() {
    println!("parameter {}", unwrapped(settled(11)));
    let values: Vec<u32> = [settled(1), settled(2)]
        .into_iter()
        .map(|Ok(value)| value)
        .collect();
    println!("closure {values:?}");
    for Ok(value) in [settled(3), settled(4)] {
        println!("loop {value}");
    }
}

/// A tuple of locals declared before they are given values, one of which has a destructor.
fn deferred(flag: bool) {
    let (count, name);
    if flag {
        count = 1;
        name = String::from("one");
    } else {
        count = 2;
        name = String::from("two");
    }
    println!("deferred {count} {name}");
}

pub fn main() {
    lets();
    matches();
    parameters();
    deferred(true);
    deferred(false);
}
