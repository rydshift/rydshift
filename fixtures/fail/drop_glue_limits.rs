// Code that would drop a value with a destructor where that drop is not generated yet: a loop
// over an adapter that owns what it yields, a loop or a parameter that takes such values apart,
// an assignment that replaces one in an array, a move out of a standard wrapper around one, and
// the destructor of a type with bounds.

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

pub fn adapted() {
    for noisy in (0..3).map(Noisy) { //~ ERROR rydshift: a `for` loop over values with drop glue from this iterator is not generated yet
        println!("{}", noisy.0);
    }
}

pub fn taken_apart(pairs: Vec<(Noisy, Noisy)>) -> u8 {
    let mut total = 0;
    for (left, right) in pairs { //~ ERROR rydshift: a `for` loop that takes apart values with drop glue is not generated yet
        total += left.0 + right.0;
    }
    total
}

pub fn parameter((left, right): (Noisy, Noisy)) -> u8 { //~ ERROR rydshift: a parameter pattern that takes apart a value of type `(Noisy, Noisy)`, which has drop glue, is not generated yet
    left.0 + right.0
}

pub fn replaced(mut noisy: [Noisy; 2]) -> u8 {
    noisy[0] = Noisy(9); //~ ERROR rydshift: an assignment that drops the old value of this place is not generated yet
    noisy[0].0 + noisy[1].0
}

pub fn reversed(wrapped: std::cmp::Reverse<Noisy>) -> u8 {
    let inner = wrapped.0; //~ ERROR rydshift: a move out of a place of type `Noisy` is not generated for values with drop glue
    inner.0
}
