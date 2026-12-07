//! A dependency's types whose size only a pointer to them knows, which stay in the program's
//! island: one that ends in bytes, as winnow's `BStr` does, made of bytes the program lends and
//! kept as long as what is shown borrows them, shown again at an address within it, measured
//! through its trait's impl for a reference to it, and given in its box, changed and dropped
//! there; and one that ends in a trait object. Each is held by its address and its pointer's
//! metadata, the length or the vtable.

use fixtures_islands_handle_dependency::{Described, Measured, Spelled};

pub fn main() {
    let bytes = *b"spelled";
    let spelled = Spelled::new(&bytes);
    let tail = spelled.tail(3);
    println!("{} {} {}", spelled.text(), tail.text(), (&tail).measure());
    let mut boxed = Spelled::boxed("loud");
    boxed.shout();
    println!("{} {}", boxed.text(), (&&*boxed).measure());
    drop(boxed);
    let described = Described::boxed(7);
    println!("{}", described.text());
}
