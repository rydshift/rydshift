use super::{Shape, Square};

#[expect(
    private_interfaces,
    reason = "what other crates call gives a value of a trait they cannot name"
)]
pub fn made() -> Box<dyn Shape> {
    let _ = std::ptr::null::<u8>().wrapping_add(0);
    //~^ ERROR rydshift: memory accesses through raw pointers need an island, and `made` cannot be one: a `std::boxed::Box<dyn crate::shapes::Shape>` it takes or gives stays in the island, and its island value names what is private to `crate::shapes`, where the island value's code would be written, but the closing brace of the module it is declared in has code after it on the same line
    Box::new(Square(3))
}
