//! Covers: fixtures::marker_adapter_impls.
//! A marker trait of iterators implemented for `Copied<I>` under the impl's own bound
//! `Copied<I>: Iterator`, as surrealdb-diskann's `UniqueIter` is: rustc names what the adapter
//! yields there only by itself, which is what the items of `I` point to, as only the impl of
//! `Copied` meets that bound; and code bounded by the marker trait, handed a range and copied
//! slices.

use std::fmt::Debug;

/// Iterators trusted to yield no item twice.
pub trait UniqueIter: Iterator {}

impl UniqueIter for std::ops::Range<u32> {}

impl UniqueIter for std::slice::Iter<'_, u32> {}

/// The adapter is an iterator only by its own bound here, which says nothing of what it yields.
impl<I> UniqueIter for std::iter::Copied<I>
where
    I: UniqueIter,
    std::iter::Copied<I>: Iterator,
{
}

fn listed<I: UniqueIter>(label: &str, items: I) -> usize
where
    I::Item: Debug,
{
    let mut count = 0_usize;
    for item in items {
        println!("{label} {item:?}");
        count += 1;
    }
    count
}

#[expect(
    clippy::iter_cloned_collect,
    reason = "the vector is collected from the adapter the marker trait is implemented for"
)]
pub fn main() {
    let values = [4_u32, 9, 2];
    println!("range {}", listed("range", 3_u32..6));
    println!("copied {}", listed("copied", values.iter().copied()));
    let twice: Vec<u32> = values.iter().copied().collect();
    println!("again {}", listed("again", twice.iter().copied()));
}
