//! An impl whose `where` clause bounds a standard iterator by a subtrait of `Iterator`, as
//! `btree_set::Iter<'a, T>: FusedIterator` does, which also makes that iterator an `Iterator` by
//! the bound: what it yields is still what the standard library's impl says. Where no impl says,
//! as for an iterator a parameter's bound gives, or one over a parameter's elements, the bound
//! does.

use std::collections::BTreeSet;
use std::collections::btree_set;
use std::iter::FusedIterator;

struct Members<'a, T> {
    inner: btree_set::Iter<'a, T>,
}

impl<'a, T> Iterator for Members<'a, T> {
    type Item = &'a T;

    fn next(&mut self) -> Option<&'a T> {
        self.inner.next()
    }
}

impl<'a, T: 'a> FusedIterator for Members<'a, T> where btree_set::Iter<'a, T>: FusedIterator {}

/// A standard adapter whose impl of `Iterator` has bounds of its own, as `btree_set::Difference`'s
/// `T: Ord`, bounded the same way: what it yields is still the impl's.
struct Missing<'a, T: 'a> {
    inner: btree_set::Difference<'a, T>,
}

impl<'a, T: Ord> Iterator for Missing<'a, T> {
    type Item = &'a T;

    fn next(&mut self) -> Option<&'a T> {
        self.inner.next()
    }
}

impl<'a, T> FusedIterator for Missing<'a, T>
where
    T: Ord,
    btree_set::Difference<'a, T>: FusedIterator,
{
}

fn drained<I: FusedIterator<Item = u32>>(mut iterator: I) -> (Vec<u32>, Option<u32>) {
    let seen: Vec<u32> = iterator.by_ref().collect();
    (seen, iterator.next())
}

/// Adapts the iterator an `impl IntoIterator` gives, which only its bound says yields `S`.
fn names<S: Into<String>>(names: impl IntoIterator<Item = S>) -> Vec<String> {
    names.into_iter().map(Into::into).collect()
}

/// Adapts an iterator over elements of a parameter's type.
fn firsts<T: Ord>(items: &[T]) -> Vec<bool> {
    let mut seen = BTreeSet::new();
    items.iter().map(|item| seen.insert(item)).collect()
}

pub fn main() {
    let set = BTreeSet::from([3_u32, 1, 2]);
    let members = Members { inner: set.iter() };
    println!("{:?}", drained(members.copied()));
    let others = BTreeSet::from([2_u32]);
    println!(
        "{:?}",
        drained(
            Missing {
                inner: set.difference(&others)
            }
            .copied()
        )
    );
    println!("{:?} {:?}", names(["a", "b"]), firsts(&[2, 1, 2]));
}
