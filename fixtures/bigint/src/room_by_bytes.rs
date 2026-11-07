//! Room asked of a vector and a deque for a count that fits a `usize` but whose bytes do not fit
//! an `isize`: a capacity overflow by the layout of the elements, past 2^53.

use std::collections::VecDeque;

pub fn main() {
    let roomy: Vec<u64> = Vec::with_capacity(4);
    println!("{}", roomy.capacity());
}

#[expect(
    clippy::reserve_after_initialization,
    reason = "a reserve of an empty vector past what can be laid out is what panics"
)]
pub fn panic_case_vector_reserve_by_bytes() {
    let mut huge: Vec<u64> = Vec::new();
    huge.reserve(usize::MAX / 4);
}

pub fn panic_case_deque_with_capacity_by_bytes() {
    let deque: VecDeque<u64> = VecDeque::with_capacity(usize::MAX / 4);
    println!("{}", deque.capacity());
}
