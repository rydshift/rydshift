//! A mutable projection of a pinned box writes the value the box owns.

use std::pin::Pin;

pub fn main() {
    let mut boxed: Pin<Box<u32>> = Box::pin(4);
    *boxed.as_mut() += 3;
    println!("{}", *boxed);
}
