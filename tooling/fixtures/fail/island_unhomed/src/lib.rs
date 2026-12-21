//! The code of an island value whose trait is private to a module is written at that module's
//! end. Where the module's closing brace has code after it on its line and no line of it ends
//! with an item, there is no end to write it at. The island function that gives the value is
//! public, so other crates call it and no caller of this crate's can be an island function in its
//! place, and it is refused, though the module it is declared in has a file of its own.

#[rustfmt::skip]
mod shapes { trait Shape { fn area(&self) -> u32; } struct Square(u32); impl Shape for Square { fn area(&self) -> u32 { self.0 * self.0 } } pub mod made; pub fn area() -> u32 { made::made().area() } } pub use shapes::{area, made::made};
