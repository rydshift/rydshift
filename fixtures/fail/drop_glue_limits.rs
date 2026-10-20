// Code that would drop a value with a destructor where that drop is not generated yet: a move out
// of a standard wrapper around one, and the destructor of a type with bounds.

use std::fmt::Display;

pub struct Noisy(pub u8);

impl Drop for Noisy {
    fn drop(&mut self) {
        println!("drop {}", self.0);
    }
}

pub struct Guard<T: Display>(pub T);

impl<T: Display> Drop for Guard<T> {
    fn drop(&mut self) { //~ ERROR rydshift: the destructor of a type whose parameters have trait bounds is not generated yet
        println!("{}", self.0);
    }
}

pub fn guarded() {
    let _guard = Guard(1);
}

pub fn reversed(wrapped: std::cmp::Reverse<Noisy>) -> u8 {
    let inner = wrapped.0; //~ ERROR rydshift: a move out of a place of type `Noisy` is not generated for values with drop glue
    inner.0
}
