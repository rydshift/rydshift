//! Covers: fixtures::formatting, fixtures::issue_formatting, fixtures::format_failures.
//! Format specs: alignment, fill, sign, zero padding, precision (ties included), width and
//! precision from arguments and captures, radixes with and without `#`, exponents, escapes,
//! positional and named arguments; derived `Debug` and `{:#?}` of nested structs, enums, maps,
//! tuples, options and text with escapes; a `Display` that writes lines, one that pads and one
//! that reads its flags; a formatter that fails (`write!` keeps what was written, `format!`,
//! `to_string` and printing panic); assertion messages.

use std::collections::BTreeMap;
use std::fmt::{self, Display, Formatter, Write};

#[derive(Debug)]
struct Child {
    name: String,
    values: Vec<i32>,
}

#[derive(Debug)]
enum State {
    Ready,
    Working(i32),
    Failed { code: i32 },
}

#[derive(Debug)]
struct Nested {
    child: Child,
    states: Vec<State>,
    labels: BTreeMap<String, i32>,
    pair: (i32, Option<String>),
}

struct Label(String, i32);

impl Display for Label {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}", self.0)?;
        writeln!(formatter, ":{}", self.1)?;
        write!(formatter, "done")
    }
}

struct Padded(&'static str);

impl Display for Padded {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        formatter.pad(self.0)
    }
}

struct Flags;

impl Display for Flags {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        write!(
            formatter,
            "alternate={} width={:?}",
            formatter.alternate(),
            formatter.width()
        )
    }
}

/// Writes part of itself, then fails.
struct Failing;

impl Display for Failing {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        formatter.write_str("partial")?;
        Err(fmt::Error)
    }
}

fn failed(fails: bool) -> fmt::Result {
    if fails { Err(fmt::Error) } else { Ok(()) }
}

fn specs() {
    println!(
        "{:?} {:?} {:?} {:?}",
        format!("{:>5}", 12),
        format!("{:<5}", 12),
        format!("{:^7}", 12),
        format!("{:*^9}", "hi")
    );
    for value in [-12, 0, 12] {
        println!("{:?} {:?}", format!("{value:+}"), format!("{value:05}"));
    }
    for value in [2.675, 0.125, 1e10, 12.34567] {
        println!(
            "{:?} {:?} {:?}",
            format!("{value:.2}"),
            format!("{value:>8.3}"),
            format!("{value:08.2}")
        );
    }
    println!(
        "{:?} {:?} {:?}",
        format!("{:8.3}", 12.3456),
        format!("{:e}", 1234.0),
        format!("{:E}", 1234.0)
    );
    println!(
        "{:?} {:?} {:?} {:?}",
        format!("{:x}", 255),
        format!("{:X}", 255),
        format!("{:o}", 255),
        format!("{:b}", 10)
    );
    println!(
        "{:?} {:?} {:?}",
        format!("{:#x}", 255),
        format!("{:#b}", 10),
        format!("{:#010x}", 255)
    );
    let name = "Ada";
    let width = 6;
    println!(
        "{:?} {:?} {:?}",
        format!("{v}", v = 1),
        format!("hello {name}"),
        format!("{0} {1} {0}", "a", "b")
    );
    println!(
        "{:?} {:?} {:?} {:?}",
        format!("{:1$}", 7, 5),
        format!("{:.*}", 3, 1.23456),
        format!("{:width$}", 9),
        format!("{:>width$}", 7)
    );
    println!("{:?}", format!("{{ {value} }}", value = "value"));
}

fn derived() {
    let nested = Nested {
        child: Child {
            name: "Ada".to_owned(),
            values: vec![1, 2, 3],
        },
        states: vec![State::Ready, State::Working(3), State::Failed { code: 7 }],
        labels: BTreeMap::from([("a".to_owned(), 1), ("b".to_owned(), 2)]),
        pair: (9, Some("nine".to_owned())),
    };
    println!(
        "{:?}",
        (
            &nested.child.name,
            &nested.child.values,
            nested.states.len(),
            &nested.labels,
            &nested.pair
        )
    );
    for state in &nested.states {
        match state {
            State::Ready => println!("state ready"),
            State::Working(value) => println!("state working {value}"),
            State::Failed { code } => println!("state failed {code}"),
        }
    }
    println!("{nested:?}");
    println!("{nested:#?}");
    println!(
        "{:?} {:?} {:?}",
        (1, "two", Some(3)),
        Some(Some(None::<i32>)),
        "quote\" newline\n unicode é"
    );
    println!("{:?} {:?} {:?} {:?}", 'a', '\n', '🦀', vec![0u8; 5]);
}

fn writers() {
    println!("display label = {}", Label("item".to_owned(), 4));
    let mut output = String::new();
    if write!(&mut output, "{}", Label("written".to_owned(), 5)).is_ok() {
        println!("write output = {output:?}");
    }
    println!(
        "{:?} {} {:#10}",
        format!("{:>8}", Padded("pad")),
        Flags,
        Flags
    );
    let mut text = String::new();
    let written = write!(text, "<{}> never", Failing);
    println!(
        "{written:?} {text:?} {:?} {:?}",
        failed(true),
        failed(false)
    );
    match failed(true) {
        Err(fmt::Error) => println!("matched the error"),
        Ok(()) => println!("never printed"),
    }
    print!("print prefix ");
    println!("then line");
    eprintln!("formatting stderr = {}", 1);
    assert_eq!(vec![1, 2], vec![1, 2], "successful custom equality");
    assert_ne!(
        std::hint::black_box(vec![1, 2]),
        vec![2, 1],
        "successful custom inequality"
    );
    println!("assertions passed");
}

pub fn main() {
    specs();
    derived();
    writers();
}

pub fn panic_case_formatted_message() {
    let code = 17;
    panic!("formatted panic: code={code}");
}

pub fn panic_case_assert_eq_message() {
    assert_eq!(
        std::hint::black_box(1),
        2,
        "custom equality message: {}",
        17
    );
}

pub fn panic_case_assert_ne_message() {
    assert_ne!(
        std::hint::black_box(4),
        4,
        "custom inequality message: {}",
        "same"
    );
}

pub fn panic_case_format_failure() {
    let text = format!("<{}>", Failing);
    println!("{text}");
}

pub fn panic_case_to_string_failure() {
    let text = Failing.to_string();
    println!("{text}");
}

pub fn panic_case_print_failure() {
    print!("before ");
    println!("<{}> never", Failing);
}
