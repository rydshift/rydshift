//! Items their own attribute sets to `checked`, in a module the build leaves wrapping.

/// The power of a base, which overflows past `u32::MAX`.
#[cfg_attr(rydshift, rydshift_tool::translate(integers = "checked"))]
pub fn power(base: u32, exponent: u32) -> u32 {
    base.pow(exponent)
}

/// A sum of every value, which overflows past `u8::MAX`.
#[cfg_attr(rydshift, rydshift_tool::translate(integers = "checked"))]
pub fn summed(values: &[u8]) -> u8 {
    values.iter().sum()
}

/// Steps from `start` by `step`, a closure in an item that is checked.
#[cfg_attr(rydshift, rydshift_tool::translate(integers = "checked"))]
pub fn stepped(start: i16, step: i16, count: usize) -> Vec<i16> {
    let mut current = start;
    (0..count)
        .map(|_| {
            let value = current;
            current += step;
            value
        })
        .collect()
}

pub fn main() {
    println!("{}", power(2, 31));
    println!("{}", summed(&[100, 100, 55]));
    println!("{:?}", stepped(32_000, 300, 3));
}

pub fn panic_case_power() {
    println!("{}", power(2, 32));
}

pub fn panic_case_summed() {
    println!("{}", summed(&[100, 100, 56]));
}

pub fn panic_case_stepped() {
    println!("{:?}", stepped(32_000, 300, 4));
}
