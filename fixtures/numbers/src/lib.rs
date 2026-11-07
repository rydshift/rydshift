//! Parity fixtures for a build that holds every integer as a number and writes its operators as
//! JavaScript's own (`holding = "number"`, `integers = "unchecked"`). Nothing here overflows, and
//! every value is exact in a number but the bounds of the wider types, which are held exactly.
//! Each `pub mod` is a fixture module, as in `fixtures`.

#[cfg_attr(rydshift, rydshift_tool::translate(integers = "checked"))]
pub mod checked_scope;
pub mod narrow_operators;
pub mod standard_library;
pub mod wide_crossings;
pub mod wide_integers;
