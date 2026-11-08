//! Covers: fixtures_numbers::checked_scope.
//! A module set back to checked arithmetic by its declaration's attribute: its operators are the
//! runtime's, which panic where Rust's do, on integers the program holds as numbers.

fn add(left: u8, right: u8) -> u8 {
    left + right
}

fn multiply(left: u64, right: u64) -> u64 {
    left * right
}

pub fn main() {
    println!("{} {}", add(100, 100), multiply(3_000_000, 3_000_000));
}

pub fn panic_case_narrow_overflow() {
    println!("{}", add(200, 100));
}

pub fn panic_case_wide_overflow() {
    println!("{}", multiply(5_000_000_000, 5_000_000_000));
}
