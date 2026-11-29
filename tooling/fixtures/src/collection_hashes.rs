//! The standard library's collections hash as Rust's do: the length, then each element.

use std::collections::{BTreeMap, BTreeSet, VecDeque};

use crate::hashers::recorded;

pub fn main() {
    println!("{:?}", recorded(&VecDeque::from([1u8, 2])));
    println!("{:?}", recorded(&BTreeSet::from([2u8, 1])));
    println!("{:?}", recorded(&BTreeMap::from([(1u8, 'a')])));
}
