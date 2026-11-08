//! An explicit `FusedIterator` bound is a marker and hands generic code no runtime record.

use std::iter::FusedIterator;

fn total<I>(iterator: I) -> u32
where
    I: Iterator<Item = u8> + FusedIterator,
{
    iterator.map(u32::from).sum()
}

pub fn main() {
    println!(
        "{} {}",
        total([1_u8, 2, 3].into_iter()),
        total([].into_iter())
    );
}
