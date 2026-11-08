//! The parity suite's cases for a build that holds every integer as a number and writes its
//! operators as JavaScript's own (`holding = "number"`, `integers = "unchecked"`). Nothing here
//! overflows, and every value is exact in a number but the bounds of the wider types.

#[cfg_attr(rydshift, rydshift_tool::translate(integers = "checked"))]
pub mod held_checked;
pub mod held_numbers;
