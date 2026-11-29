//! Trait objects of `SliceIndex` over a slice and over text: each kind of range, a position and a
//! pair of bounds, behind a box, a shared and a mutable reference, measured, held in a struct, a
//! vector, an array and an `Option`, dropped, and handed to generic code bound by `SliceIndex`,
//! which names what the object reaches, borrowed and lent. Rust calls no method of such an object,
//! as each takes the index by value, which an unsized value cannot be.

use std::ops::Bound;
use std::slice::SliceIndex;

/// How large the index generic code is handed by reference is.
fn measured<I: SliceIndex<[u32]> + ?Sized>(index: &I) -> usize {
    std::mem::size_of_val(index)
}

/// What the index would reach, given in its place.
fn otherwise<'a, I: SliceIndex<[u32]> + ?Sized>(
    _index: &I,
    fallback: &'a I::Output,
) -> &'a I::Output {
    fallback
}

/// What the index would lend, lent in its place.
fn lent<'a, I: SliceIndex<[u32]> + ?Sized>(
    _index: &I,
    place: &'a mut I::Output,
) -> &'a mut I::Output {
    place
}

/// The size of an index of text, and what it would reach, given in its place.
fn text_otherwise<'a, I: SliceIndex<str> + ?Sized>(
    index: &I,
    fallback: &'a I::Output,
) -> (usize, &'a I::Output) {
    (std::mem::size_of_val(index), fallback)
}

/// An index of a slice with a name.
struct Named {
    name: &'static str,
    index: Box<dyn SliceIndex<[u32], Output = [u32]>>,
}

fn ranges() {
    let ranges: Vec<Box<dyn SliceIndex<[u32], Output = [u32]>>> = vec![
        Box::new(1..3),
        Box::new(2..),
        Box::new(..2),
        Box::new(0..=1),
        Box::new(..=2),
        Box::new(..),
        Box::new((Bound::Excluded(0), Bound::Unbounded)),
    ];
    let sizes: Vec<usize> = ranges.iter().map(|index| measured(&**index)).collect();
    println!("{sizes:?}");
    let values = [10_u32, 20, 30, 40];
    println!("{:?}", otherwise(&*ranges[0], &values[1..3]));
    let mut window = [1_u32, 2, 3];
    lent(&*ranges[6], &mut window[1..]).fill(7);
    println!("{window:?} {}", ranges.len());
    drop(ranges);
    let mut held = 0..1;
    let mutable: &mut dyn SliceIndex<[u32], Output = [u32]> = &mut held;
    println!("{}", measured(&*mutable));
    println!("{held:?}");
}

fn positions() {
    let position: &dyn SliceIndex<[u32], Output = u32> = &2_usize;
    let mut number = 5_u32;
    *lent(position, &mut number) += 2;
    println!("{number} {}", measured(position));
    let boxed: Box<dyn SliceIndex<[u32], Output = u32>> = Box::new(0_usize);
    println!("{} {}", otherwise(&*boxed, &9), measured(&*boxed));
    drop(boxed);
}

fn text() {
    let word: &dyn SliceIndex<str, Output = str> = &(1..3);
    println!("{:?}", text_otherwise(word, "fallback"));
    let words: [Box<dyn SliceIndex<str, Output = str>>; 3] = [
        Box::new(..2),
        Box::new(1..),
        Box::new((Bound::Included(0), Bound::Excluded(1))),
    ];
    for each in &words {
        println!("{:?}", text_otherwise(&**each, "each"));
    }
    let kept: Option<Box<dyn SliceIndex<str, Output = str> + Send>> = Some(Box::new(..));
    if let Some(index) = &kept {
        println!("{:?}", text_otherwise(&**index, "kept"));
    }
}

pub fn main() {
    ranges();
    positions();
    text();
    let named = Named {
        name: "head",
        index: Box::new(..1),
    };
    println!("{} {}", named.name, measured(&*named.index));
}
