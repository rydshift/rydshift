//! Covers: fixtures_dependent::relayed_across, fixtures_dependency::relays.
//! Another crate's generic code handed a `#[track_caller]` closure: which line the closure reports
//! where that code hands it on to the standard library, and where it calls it itself.

use std::panic::Location;

use fixtures_dependency::relays::{borrowed, called, counted, defaulted, mapped};

/// Hands what it is handed to another crate's generic code.
fn through<Call: FnOnce(u8) -> u32>(call: Call) -> Option<u32> {
    mapped(call)
}

#[track_caller]
fn tracked_through<Call: FnOnce() -> u32>(call: Call) -> u32 {
    defaulted(call)
}

#[expect(
    clippy::needless_borrows_for_generic_args,
    reason = "a borrow is what is handed on"
)]
pub fn main() {
    let tracked = #[track_caller]
    |value: u8| {
        println!("{value} at {}", Location::caller());
        u32::from(value)
    };
    println!("{:?} {:?}", mapped(tracked), through(tracked));
    println!("{:?}", through(|value| u32::from(value) + 1));
    println!("{}", called(tracked));
    println!("{} {}", borrowed(tracked), called(&tracked));
    let none = #[track_caller]
    || {
        println!("none at {}", Location::caller());
        5
    };
    println!("{}", defaulted(none));
    println!("{}", tracked_through(none));
    let mut left = 3_u8;
    let produce = #[track_caller]
    || {
        println!("produced at {}", Location::caller());
        left = left.checked_sub(1)?;
        Some(left)
    };
    println!("{}", counted(produce));
}
