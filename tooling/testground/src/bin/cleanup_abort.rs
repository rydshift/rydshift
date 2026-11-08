//! Covers: fixtures::bin::binary_cleanup_abort.
//! A destructor panics while a panic unwinds out of `main`: the process aborts, and reports both
//! panics and the abort.

use testground::kit::Brittle;

fn main() {
    let _first = Brittle::quiet("first");
    let _second = Brittle::panicking("second");
    let _third = Brittle::quiet("third");
    panic!("first panic");
}
