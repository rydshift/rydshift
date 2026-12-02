//! Covers: fixtures::slice_index_bounds.
//! Generic code that indexes a slice, a vector and text by a type parameter bound by `SliceIndex`:
//! `get`, `get_mut`, `Index` and `IndexMut` at a position, at each kind of range and at a pair of
//! bounds, a write through what it lends, the panics of an index past the end, and a container
//! whose `Index` takes any index of a slice of its array's items, as tinyvec's does.

use std::ops::{Bound, Index, IndexMut};
use std::slice::SliceIndex;

fn got<I: SliceIndex<[u32]>>(values: &[u32], index: I) -> Option<&I::Output>
where
    I::Output: std::fmt::Debug,
{
    values.get(index)
}

fn got_text<I: SliceIndex<str>>(text: &str, index: I) -> Option<&I::Output> {
    text.get(index)
}

fn indexed<C: Index<I> + ?Sized, I>(container: &C, index: I) -> &C::Output {
    &container[index]
}

fn replaced<I: SliceIndex<[u32], Output = u32>>(values: &mut [u32], index: I, value: u32) {
    if let Some(place) = values.get_mut(index) {
        *place = value;
    }
}

fn filled<C: IndexMut<I, Output = [u32]> + ?Sized, I>(container: &mut C, index: I, value: u32) {
    container[index].fill(value);
}

#[expect(
    clippy::reversed_empty_ranges,
    reason = "the fixture indexes by an empty range, which `get` answers `None` for"
)]
/// A container over an array of its own, indexed as tinyvec's `TinyVec` is: by any index of a
/// slice of the array's items.
trait Array {
    type Item;
    fn items(&self) -> &[Self::Item];
}

impl Array for [u32; 4] {
    type Item = u32;

    fn items(&self) -> &[u32] {
        self
    }
}

struct Tiny<A: Array> {
    data: A,
}

impl<A: Array, I: SliceIndex<[A::Item]>> Index<I> for Tiny<A> {
    type Output = <I as SliceIndex<[A::Item]>>::Output;

    fn index(&self, index: I) -> &Self::Output {
        &self.data.items()[index]
    }
}

pub fn main() {
    let tiny = Tiny {
        data: [3u32, 1, 4, 1],
    };
    println!("tiny {} {:?} {:?}", tiny[2], &tiny[1..3], &tiny[..]);
    let values = [10_u32, 20, 30, 40, 50];
    println!("{:?} {:?}", got(&values, 1), got(&values, 9));
    println!("{:?} {:?}", got(&values, 1..3), got(&values, ..2));
    println!("{:?} {:?}", got(&values, 3..), got(&values, ..=1));
    println!("{:?} {:?}", got(&values, 1..=4), got(&values, ..));
    println!(
        "{:?}",
        got(&values, (Bound::Excluded(0), Bound::Included(2)))
    );
    println!("{:?}", got(&values, 4..2));
    println!(
        "{:?} {:?}",
        got_text("héllo", 0..1),
        got_text("héllo", 0..2)
    );
    println!(
        "{:?}",
        got_text("héllo", (Bound::Included(1), Bound::Unbounded))
    );
    let vector = values.to_vec();
    println!("{:?} {:?}", indexed(&vector, 2), indexed(&vector, 1..=2));
    println!("{:?}", indexed("text", 1..3));
    let mut changed = values;
    replaced(&mut changed, 0, 1);
    replaced(&mut changed, 9, 2);
    println!("{changed:?}");
    filled(&mut changed[..], 2..4, 0);
    let mut owned = vec![5_u32; 4];
    filled(&mut owned, ..2, 9);
    println!("{changed:?} {owned:?}");
}

/// An index past the end panics as indexing does.
pub fn panic_case_index_past_end() {
    let values = [1_u32, 2];
    println!("{:?}", indexed(&values[..], 4));
}

/// So does a range past the end.
pub fn panic_case_range_past_end() {
    let values = vec![1_u32, 2];
    println!("{:?}", indexed(&values, 1..5));
}

/// And a range of text that cuts a character.
pub fn panic_case_text_range_inside_character() {
    println!("{:?}", indexed("héllo", 0..2));
}
