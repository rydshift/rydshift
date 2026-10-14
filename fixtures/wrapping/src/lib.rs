//! Parity fixtures for a crate compiled without overflow checks, as a release build is: an
//! integer that overflows wraps, wherever the arithmetic is, and only what panics whatever
//! the setting still does. The workspace's manifest turns the checks off for this package.

pub mod wrapping_operators;
pub mod wrapping_std_methods;
