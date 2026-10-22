//! A module `[translation.modules]` sets to `checked`, and the module in it, which takes it.

/// The sum of two bytes, which overflows past 255.
pub fn add(left: u8, right: u8) -> u8 {
    left + right
}

pub mod inner {
    /// The product of two numbers, which overflows past `i32::MAX`.
    pub fn multiply(left: i32, right: i32) -> i32 {
        left * right
    }
}

pub fn main() {
    println!("{}", add(200, 55));
    println!("{}", inner::multiply(46_340, 46_340));
}

pub fn panic_case_add() {
    println!("{}", add(200, 56));
}

pub fn panic_case_inner() {
    println!("{}", inner::multiply(46_341, 46_341));
}
