//! Covers: fixtures::bin::binary_drop_panic.
//! A destructor that panics as `main`'s scope ends unwinds from there, and the locals declared
//! before it are still dropped on the way out.

use testground::kit::Brittle;

fn main() {
    let _first = Brittle::quiet("first");
    let _second = Brittle::panicking("second");
    let _third = Brittle::quiet("third");
    println!("end of main");
}
