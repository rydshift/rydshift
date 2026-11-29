//! A formatting implementation that fails on its own: `write!` into a string gives the error
//! with what was written kept, and `format!`, `to_string` and printing panic, as Rust's do.

use std::fmt::{self, Write};

/// Writes part of itself, then fails.
struct Failing;

impl fmt::Display for Failing {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("partial")?;
        Err(fmt::Error)
    }
}

/// What a formatting function gives, made by hand.
fn failed(fails: bool) -> fmt::Result {
    if fails { Err(fmt::Error) } else { Ok(()) }
}

pub fn main() {
    let mut text = String::new();
    let written = write!(text, "<{}> never", Failing);
    println!("{written:?} {text:?}");
    println!("{:?} {:?}", failed(true), failed(false));
    match failed(true) {
        Err(fmt::Error) => println!("matched the error"),
        Ok(()) => println!("never printed"),
    }
}

pub fn panic_case_format() {
    let text = format!("<{}>", Failing);
    println!("{text}");
}

pub fn panic_case_to_string() {
    let text = Failing.to_string();
    println!("{text}");
}

pub fn panic_case_print() {
    print!("before ");
    println!("<{}> never", Failing);
}
