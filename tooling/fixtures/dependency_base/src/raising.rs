//! Generic code that makes a function value, in a module of its own: a dependent only an island of
//! which calls it registers the value at its instance, and imports nothing else of the module.

use std::ops::Mul;

fn squared<T: Copy + Mul<Output = T>>(value: T) -> T {
    value * value
}

/// `value` raised by a function chosen where the code runs.
pub fn raised<T: Copy + Mul<Output = T>>(value: T) -> T {
    let raise: fn(T) -> T = squared::<T>;
    raise(value)
}
