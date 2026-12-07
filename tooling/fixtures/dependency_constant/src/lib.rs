//! A dependency its dependents reach only for a constant, which is written where it is read, so
//! the build generates nothing of this crate.

pub const LIMIT: u8 = 7;
