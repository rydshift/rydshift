//! `integers = "unchecked"`, set for the module by its attribute: the arithmetic is the output
//! language's own, on the author's word that nothing overflows or divides by zero. Nothing here
//! does, in any width, so the program is the one Rust runs.

/// The operators of a width held as a number, and of those held as bigints.
fn operated(small: i32, wide: u64, widest: i128) -> (i32, i32, u64, u64, i128, i128) {
    let sum = small + 7;
    let product = small * -3 / 2 % 5;
    let shifted = (wide << 3) >> 1;
    let quotient = wide * 4 / 3 - 1;
    let negated = -widest * 2;
    let remainder = widest % 7 + (widest >> 2);
    (sum, product, shifted, quotient, negated, remainder)
}

/// A loop that counts down to zero and accumulates, compound assignments included.
fn accumulated(steps: u32) -> (u32, i64) {
    let mut left = steps;
    let mut total: i64 = 0;
    while left > 0 {
        total += i64::from(left) * 3;
        total -= 1;
        left -= 1;
    }
    (left, total)
}

pub fn main() {
    println!("{:?}", operated(41, 1_000_000_007, -12_345_678_901_234_567));
    println!("{:?}", operated(-9, 3, 1));
    println!("{:?}", accumulated(10));
    println!("{:?}", accumulated(0));
}
