//! A waker's and a context's `Debug`, which write the addresses of the waker's data and vtable:
//! the data of one that does nothing is null, the vtable an address of the build's.

use std::fmt::Debug;
use std::task::{Context, Waker};

fn shown<T: Debug>(value: T) -> String {
    format!("{value:?}")
}

/// Whether `text` is a pointer as `Debug` writes one: `0x`, then lowercase hex.
fn pointer(text: &str) -> bool {
    text.strip_prefix("0x").is_some_and(|digits| {
        !digits.is_empty()
            && digits
                .chars()
                .all(|digit| digit.is_ascii_digit() || ('a'..='f').contains(&digit))
    })
}

pub fn main() {
    let waker = Waker::noop();
    let text = format!("{waker:?}");
    match text.split_once(", vtable: ") {
        Some((data, rest)) => {
            println!("{data}");
            println!("{}", rest.strip_suffix(" }").is_some_and(pointer));
        }
        None => println!("no vtable in {text}"),
    }
    let pretty = format!("{waker:#?}");
    for line in pretty.lines() {
        match line.trim().strip_prefix("vtable: ") {
            Some(vtable) => println!(
                "vtable {} {}",
                vtable.len(),
                vtable.strip_suffix(',').is_some_and(pointer)
            ),
            None => println!("{line}"),
        }
    }
    let padded = format!("{waker:>8?}");
    println!("{}", padded.starts_with("Waker { data:      0x0, vtable: "));
    println!("{}", shown(waker.clone()) == text);
    let context = Context::from_waker(waker);
    println!(
        "{}",
        format!("{context:?}") == format!("Context {{ waker: {text} }}")
    );
}
