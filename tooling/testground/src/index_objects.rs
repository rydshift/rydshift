//! Covers: fixtures::slice_index_objects.
//! Trait objects of `SliceIndex` over a slice and over text, of each kind of index, behind a box
//! and a reference, held, measured and dropped, and handed to generic code bound by `SliceIndex`,
//! which names what the object reaches, borrowed and lent. Rust calls no method of such an
//! object, as each takes the index by value.

use std::ops::Bound;
use std::slice::SliceIndex;

fn measured<I: SliceIndex<[u8]> + ?Sized>(index: &I) -> usize {
    std::mem::size_of_val(index)
}

fn lent<'a, I: SliceIndex<[u8]> + ?Sized>(
    index: &I,
    place: &'a mut I::Output,
) -> (usize, &'a mut I::Output) {
    (measured(index), place)
}

fn text<'a, I: SliceIndex<str> + ?Sized>(
    index: &I,
    fallback: &'a I::Output,
) -> (usize, &'a I::Output) {
    (std::mem::size_of_val(index), fallback)
}

/// An index of bytes, kept.
struct Kept(Box<dyn SliceIndex<[u8], Output = [u8]>>);

pub fn main() {
    let ranges: Vec<Box<dyn SliceIndex<[u8], Output = [u8]>>> = vec![
        Box::new(1..3),
        Box::new(2..),
        Box::new(..2),
        Box::new(0..=1),
        Box::new(..=2),
        Box::new(..),
        Box::new((Bound::Excluded(0), Bound::Unbounded)),
    ];
    let sizes: Vec<usize> = ranges.iter().map(|index| measured(&**index)).collect();
    let mut bytes = [1_u8, 2, 3];
    lent(&*ranges[3], &mut bytes[1..]).1.fill(9);
    println!("{sizes:?} {bytes:?}");
    drop(ranges);
    let position: &dyn SliceIndex<[u8], Output = u8> = &1_usize;
    let mut byte = 4_u8;
    *lent(position, &mut byte).1 += 1;
    let mut range = 0..2;
    let mutable: &mut dyn SliceIndex<[u8], Output = [u8]> = &mut range;
    println!("{byte} {} {range:?}", measured(&*mutable));
    let word: Box<dyn SliceIndex<str, Output = str>> =
        Box::new((Bound::Included(0), Bound::Excluded(1)));
    let kept: Option<Box<dyn SliceIndex<str, Output = str> + Send>> = Some(Box::new(1..));
    if let Some(index) = &kept {
        println!("{:?} {:?}", text(&*word, "word"), text(&**index, "kept"));
    }
    let held = Kept(Box::new(..1));
    println!("{}", measured(&*held.0));
}
