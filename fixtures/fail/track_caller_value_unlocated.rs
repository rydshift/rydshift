//@ backend: swift
// A `#[track_caller]` function as a value held in a local and called there: Rust reports the
// call's location, which a value made before it cannot carry.

#[track_caller]
fn tracked(value: u8) -> u8 {
    value
}

pub fn main() {
    let held = tracked; //~ ERROR a `#[track_caller]` function as a value that is not called through a bound's `Fn` trait or as a function pointer
    println!("{}", held(1));
}
