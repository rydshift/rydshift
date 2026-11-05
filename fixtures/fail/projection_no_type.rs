// A type whose field names a projection of its parameter is named at each projection, normalized
// where the type is named. Named at a type the projection's trait has no impl for, the projection
// is no type, and the iterator the field holds has no item to name it by.

use std::iter::Fuse;

pub struct Unbounded<I> {
    pub inner: Fuse<I>,
}

pub fn named() -> bool {
    let none: Option<Unbounded<String>> = None; //~ ERROR rydshift: `Unbounded<std::string::String>` holds a value of `<std::string::String as std::iter::Iterator>::Item`, which is no type here
    //~^ ERROR rydshift: `Unbounded<std::string::String>` holds a value of `<std::string::String as std::iter::Iterator>::Item`, which is no type here
    none.is_some() //~ ERROR rydshift: `Unbounded<std::string::String>` holds a value of `<std::string::String as std::iter::Iterator>::Item`, which is no type here
}
