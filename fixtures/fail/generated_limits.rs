// What the back end does not generate among the standard library's values: `as_deref` through
// a `Deref` whose impl has bounds.

use std::fmt::Display;
use std::ops::Deref;

pub struct Shown<T: Display>(pub T);

impl<T: Display> Deref for Shown<T> {
    type Target = T;
    fn deref(&self) -> &T {
        &self.0
    }
}

pub fn dereferenced(value: Option<Shown<u8>>) -> Option<u8> {
    value.as_deref().copied()
    //~^ ERROR rydshift: `as_deref` through a `Deref` impl with bounds is not generated
}
