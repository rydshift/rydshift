//! Borrowed hash and tree set operators, plus operator witnesses selected in items with distinct
//! overflow decisions.

use std::collections::{BTreeSet, HashSet};
use std::ops::Add;

fn added<T: Add<Output = T>>(left: T, right: T) -> T {
    left + right
}

#[cfg_attr(rydshift, rydshift_tool::translate(integers = "wrapping"))]
fn wrapping_witness() -> u8 {
    added(20, 22)
}

#[cfg_attr(rydshift, rydshift_tool::translate(integers = "checked"))]
fn checked_witness() -> u8 {
    [40, 2].into_iter().sum()
}

pub fn main() {
    let hash_left = HashSet::from([1, 2, 3]);
    let hash_right = HashSet::from([2, 3, 4]);
    let hash_results = [
        &hash_left & &hash_right,
        &hash_left | &hash_right,
        &hash_left ^ &hash_right,
        &hash_left - &hash_right,
    ];
    for result in hash_results {
        let mut values: Vec<_> = result.into_iter().collect();
        values.sort();
        println!("{values:?}");
    }

    let tree_left = BTreeSet::from([1, 2, 3]);
    let tree_right = BTreeSet::from([2, 3, 4]);
    println!("{:?}", &tree_left & &tree_right);
    println!("{:?}", &tree_left | &tree_right);
    println!("{:?}", &tree_left ^ &tree_right);
    println!("{:?}", &tree_left - &tree_right);
    println!("{} {}", wrapping_witness(), checked_witness());
}
