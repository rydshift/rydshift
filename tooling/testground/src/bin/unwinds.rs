//! Covers: fixtures::bin::binary_panic, fixtures::bin::binary_panic_unwinds.
//! A panic in a function `main` called unwinds through it and out of `main`, dropping the locals
//! of each on the way, and ends the process with the panic's status.

use testground::kit::Loud;

fn check(value: i32) -> i32 {
    let _guard = Loud("check");
    if value > 5 {
        panic!("bad value {value}");
    }
    value
}

fn main() {
    let _outer = Loud("outer");
    println!("checked {}", check(3));
    println!("checked {}", check(7));
}
