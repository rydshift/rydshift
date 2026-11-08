//! Covers: fixtures::custom_try, fixtures::try_operator, fixtures::poll_values.
//! `?` on results, with `From` converting the error and widening it; on options; in loops, as a
//! statement, inside a block within an expression, after `map_err`; on a crate's own `Try`, whose
//! residual becomes the return value, on `ControlFlow`, and on a `Poll` of a `Result` or of an
//! `Option` of one, with `Poll`'s own methods; and what parsing an integer reports at its edges.

use std::convert::Infallible;
use std::num::ParseIntError;
use std::ops::{ControlFlow, FromResidual, Try};
use std::task::Poll;

#[derive(Debug)]
enum Failure {
    Parse,
    Negative,
}

impl From<ParseIntError> for Failure {
    fn from(_error: ParseIntError) -> Self {
        Self::Parse
    }
}

struct Number(i32);

impl Number {
    fn doubled(&self) -> i32 {
        self.0 * 2
    }
}

fn make_number(source: &str) -> Result<Number, ParseIntError> {
    Ok(Number(source.parse()?))
}

fn plus_one(source: &str) -> Result<i32, ParseIntError> {
    Ok(make_number(source)?.doubled() + 1)
}

fn check(value: i32) -> Result<(), &'static str> {
    if value >= 0 { Ok(()) } else { Err("negative") }
}

fn statement(value: i32) -> Result<i32, &'static str> {
    check(value)?;
    Ok(value + 10)
}

fn half(value: Option<i32>) -> Option<i32> {
    Some(value? / 2)
}

fn trimmed(value: Option<String>) -> Option<usize> {
    Some(value?.trim().len())
}

fn continued(value: Option<()>) -> Option<&'static str> {
    value?;
    Some("continued")
}

fn option_total(values: &[Option<i32>]) -> Option<i32> {
    let mut total = 0;
    for value in values {
        total += (*value)?;
    }
    Some(total)
}

fn result_total(values: &[&str]) -> Result<i32, ParseIntError> {
    let mut total = 0;
    for value in values {
        total += value.parse::<i32>()?;
    }
    Ok(total)
}

fn converted(source: &str) -> Result<i32, Failure> {
    let value = source.parse::<i32>()?;
    if value < 0 {
        Err(Failure::Negative)
    } else {
        Ok(value)
    }
}

fn widened(value: Result<u8, u8>) -> Result<u16, u16> {
    Ok(u16::from(value?))
}

fn two_mapped(left: &str, right: &str) -> Result<i32, String> {
    let first = left
        .parse::<i32>()
        .map_err(|error| format!("left: {error}"))?;
    let second = right
        .parse::<i32>()
        .map_err(|error| format!("right: {error}"))?;
    Ok(first + second)
}

fn nested(source: &str) -> Result<i32, ParseIntError> {
    Ok(3 * {
        let parsed = source.parse::<i32>()?;
        parsed + 1
    })
}

struct Outcome<T>(Result<T, u8>);

impl<T> Try for Outcome<T> {
    type Output = T;
    type Residual = Result<Infallible, u8>;

    fn from_output(output: T) -> Self {
        Self(Ok(output))
    }

    fn branch(self) -> ControlFlow<Self::Residual, Self::Output> {
        match self.0 {
            Ok(value) => ControlFlow::Continue(value),
            Err(error) => ControlFlow::Break(Err(error)),
        }
    }
}

impl<T> FromResidual<Result<Infallible, u8>> for Outcome<T> {
    fn from_residual(residual: Result<Infallible, u8>) -> Self {
        match residual {
            Ok(never) => match never {},
            Err(error) => Self(Err(error)),
        }
    }
}

fn add_one(value: Outcome<i32>) -> Outcome<i32> {
    Outcome::from_output(value? + 1)
}

fn increment(value: ControlFlow<u8, u8>) -> ControlFlow<u8, u8> {
    ControlFlow::Continue(value? + 1)
}

#[derive(Debug)]
struct Code(u8);

impl From<u8> for Code {
    fn from(code: u8) -> Code {
        Code(code)
    }
}

fn ready_value(polled: Poll<Result<u8, u8>>) -> Poll<Result<u16, Code>> {
    let value: Poll<u8> = polled?;
    value.map(|value| Ok(u16::from(value) * 10))
}

fn streamed(polled: Poll<Option<Result<u8, String>>>) -> Poll<Option<Result<usize, String>>> {
    let value: Poll<Option<u8>> = polled?;
    value.map(|item| item.map(|byte| Ok(usize::from(byte) + 1)))
}

fn in_result(polled: Poll<Result<u8, String>>) -> Result<bool, String> {
    Ok(polled?.is_ready())
}

fn result_in_poll(value: Result<u8, u8>) -> Poll<Result<u8, Code>> {
    Poll::Ready(Ok(value? + 1))
}

fn result_in_stream(value: Result<u8, String>) -> Poll<Option<Result<u8, String>>> {
    Poll::Ready(Some(Ok(value? * 2)))
}

fn polls() {
    println!(
        "{:?} {:?} {:#?}",
        Poll::Ready(3).map(|value| value * 2),
        Poll::<u8>::Pending.map(|value| value * 2),
        Poll::Ready((1, 'x'))
    );
    println!(
        "{} {} {:?}",
        Poll::Ready(1) < Poll::Pending,
        Poll::Ready(2) == Poll::Ready(2),
        Poll::Ready(3).cmp(&Poll::Ready(1))
    );
    for polled in [Poll::Ready(Ok(4)), Poll::Ready(Err(String::from("bad")))] {
        println!(
            "{:?} {:?}",
            polled.clone().map_ok(|value: u8| value + 1),
            polled.map_err(|error| error.len())
        );
    }
    let item: Poll<Option<Result<u8, String>>> = Poll::Ready(Some(Ok(7)));
    let ended: Poll<Option<Result<u8, String>>> = Poll::Ready(None);
    println!(
        "{:?} {:?}",
        item.map_ok(|value| u32::from(value) * 3),
        ended.map_err(|error| error.len())
    );
    println!(
        "{:?}",
        [Poll::Ready(Ok(5)), Poll::Ready(Err(9)), Poll::Pending].map(ready_value)
    );
    println!(
        "{:?}",
        [
            Poll::Ready(Some(Ok(1))),
            Poll::Ready(Some(Err(String::from("no")))),
            Poll::Ready(None),
            Poll::Pending
        ]
        .map(streamed)
    );
    println!(
        "{:?}",
        [
            Poll::Ready(Ok(1)),
            Poll::Ready(Err(String::from("x"))),
            Poll::Pending
        ]
        .map(in_result)
    );
    if let Poll::Ready(Err(Code(code))) = ready_value(Poll::Ready(Err(42))) {
        println!("code {code}");
    }
    println!(
        "{:?} {:?} {:?} {:?}",
        result_in_poll(Ok(1)),
        result_in_poll(Err(2)),
        result_in_stream(Ok(3)),
        result_in_stream(Err(String::from("stop")))
    );
}

pub fn main() {
    println!("{:?}", ["0", "41", "-2", "bad"].map(plus_one));
    println!(
        "{:?} {:?} {:?} {:?}",
        [-1, 7].map(statement),
        [None, Some(0), Some(9)].map(half),
        [Some(" hi ".to_owned()), None].map(trimmed),
        [Some(()), None].map(continued)
    );
    println!(
        "{:?} {:?} {:?}",
        option_total(&[Some(1), Some(2)]),
        option_total(&[Some(1), None, Some(3)]),
        option_total(&[])
    );
    println!(
        "{:?} {:?} {:?}",
        result_total(&["1", "2"]),
        result_total(&["1", "x", "3"]),
        result_total(&[])
    );
    println!(
        "{:?} {:?} {:?}",
        ["7", "-1", "bad"].map(converted),
        widened(Ok(7)),
        widened(Err(9))
    );
    println!(
        "{:?} {:?}",
        [("2", "3"), ("x", "3"), ("2", "x")].map(|(left, right)| two_mapped(left, right)),
        ["2", "x"].map(nested)
    );
    println!(
        "{:?} {:?} {:?} {:?}",
        add_one(Outcome(Ok(4))).0,
        add_one(Outcome(Err(7))).0,
        increment(ControlFlow::Continue(4)),
        increment(ControlFlow::Break(7))
    );
    println!(
        "{:?}",
        [
            "",
            " 12 ",
            "1e3",
            "12.5",
            "-0",
            "+5",
            "2147483648",
            "-2147483649"
        ]
        .map(str::parse::<i32>)
    );
    println!(
        "{:?} {:?} {:?}",
        "128".parse::<i8>(),
        "-1".parse::<u8>(),
        u128::MAX.to_string().parse::<u128>()
    );
    polls();
}
