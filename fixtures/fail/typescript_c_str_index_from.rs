//@ backend: typescript
// A `CStr` indexed from a position panics at a line of the library's that the location table
// does not hold, so each index, written out or through a bound, is an error where it is.

use std::ffi::CStr;
use std::ops::{Index, RangeFrom};

pub fn tail(text: &CStr) -> &CStr {
    &text[1..]
    //~^ ERROR rydshift: the TypeScript back end does not translate a `CStr` indexed from a position, whose panic is at a line of the library's that the location table does not hold
}

fn indexed<T: Index<RangeFrom<usize>, Output = CStr> + ?Sized>(value: &T) -> &CStr {
    &value[1..]
}

pub fn bounded(text: &CStr) -> &CStr {
    indexed(text)
    //~^ ERROR rydshift: the TypeScript back end does not translate a `CStr` indexed from a position, whose panic is at a line of the library's that the location table does not hold
}
