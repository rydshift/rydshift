//! A standard adapter can be named at a type that does not implement its input trait, while no
//! value of that instantiation is constructed.

use std::iter::Fuse;

pub struct Unbounded<Input> {
    pub inner: Fuse<Input>,
}

pub fn main() {
    let none: Option<Unbounded<String>> = None;
    println!("{}", none.is_some());
}
