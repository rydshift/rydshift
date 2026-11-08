//! The parity suite's cases for a crate of edition 2021 compiled without overflow checks, as a
//! release build is: an integer that overflows wraps, and temporaries live as 2021's do. The
//! workspace's manifest turns the checks off for this package.

pub mod later_temporaries;
pub mod wrapped_arithmetic;
