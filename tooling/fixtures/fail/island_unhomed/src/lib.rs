//! The code of an island value whose trait is private to a module is written at that module's
//! end. Where the module's closing brace has code after it on its line and no line of it ends
//! with an item, there is no end to write it at, and the island function that gives the value is
//! refused, though the module it is declared in has a file of its own. A `use` names it, so its
//! callers cannot be island functions in its place.

#[rustfmt::skip]
mod shapes { trait Shape { fn area(&self) -> u32; } struct Square(u32); impl Shape for Square { fn area(&self) -> u32 { self.0 * self.0 } } mod made; use made::made; pub fn area() -> u32 { made().area() } } pub fn area() -> u32 { shapes::area() }
