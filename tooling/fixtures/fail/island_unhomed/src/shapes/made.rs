use super::{Shape, Square};

pub(super) fn made() -> Box<dyn Shape> {
    let _ = std::ptr::null::<u8>().wrapping_add(0);
    //~^ ERROR rydshift: memory accesses through raw pointers need an island, and `made` cannot be one: it returns a `std::boxed::Box<dyn shapes::Shape>`, whose island value names what is private to `crate::shapes`, where the island value's code would be written, but the closing brace of the module it is declared in has code after it on the same line
    Box::new(Square(3))
}
