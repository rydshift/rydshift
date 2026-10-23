//! Parity fixtures for the translation decisions a build configures: `[translation]`, a table
//! of it for a module, and `#[rydshift::translate(..)]`, read from the innermost scope out.
//! Each `pub mod` is a fixture module, as in `fixtures`.

pub mod bounds;
#[cfg_attr(rydshift, rydshift::translate(integers = "checked"))]
pub mod by_attribute;
pub mod by_item;
pub mod by_table;
pub mod enums;
pub mod equality;
pub mod single;
pub mod template;
