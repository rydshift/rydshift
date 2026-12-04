//! Trimming, splitting and stripping text, its character boundaries and a `char`'s escape, making
//! hashers, copying into and within a slice, reaching into a slice unchecked, and filling,
//! rotating and splitting slices.

use std::hash::{BuildHasherDefault, DefaultHasher, RandomState};
use std::ops::Bound;

pub(super) fn text_and_slices() {
    println!(
        "{:?} {:?} {:?} {:?}",
        " a  b\tc ".split_ascii_whitespace().collect::<Vec<&str>>(),
        "  x  ".trim_ascii(),
        "  x  ".trim_ascii_start(),
        "  x  ".trim_ascii_end()
    );
    println!(
        "{:?} {:?} {:?} {:?}",
        "[x]".strip_circumfix("[", "]"),
        "x]".strip_circumfix("[", "]"),
        "pre-x".trim_prefix("pre-"),
        "x.rs".trim_suffix(".rs")
    );
    println!(
        "{} {} {}",
        "héllo".floor_char_boundary(2),
        "héllo".ceil_char_boundary(2),
        '\n'.escape_debug().collect::<String>()
    );
    let _state = RandomState::new();
    let _default: BuildHasherDefault<DefaultHasher> = BuildHasherDefault::new();
    let mut target = [0_u8; 3];
    target.copy_from_slice(&[1, 2, 3]);
    let mut moved = [1, 2, 3, 4, 5];
    moved.copy_within(1..4, 0);
    println!("{moved:?}");
    moved.copy_within(..2, 3);
    println!("{moved:?}");
    let mut overlapping = vec![1, 2, 3, 4, 5, 6];
    overlapping.copy_within(0..=2, 2);
    println!("{overlapping:?}");
    overlapping[1..].copy_within(3.., 0);
    println!("{overlapping:?}");
    overlapping.copy_within((Bound::Excluded(0), Bound::Included(2)), 4);
    println!("{overlapping:?}");
    // SAFETY: the index and the range are in the array.
    let (third, middle) = unsafe { (*moved.get_unchecked(2), moved.get_unchecked(1..3)) };
    println!("{third} {middle:?}");
    // SAFETY: the vector has a first element.
    unsafe { *overlapping.get_unchecked_mut(0) = 9 };
    println!("{overlapping:?}");
    let text = "añb✓c";
    // SAFETY: each range ends on a character boundary of the text.
    let (head, tail, whole) = unsafe {
        (
            text.get_unchecked(..3),
            text.get_unchecked(3..),
            text.get_unchecked(..),
        )
    };
    println!("{head} {tail} {whole}");
    let mut left = vec![1];
    let mut right = vec![2, 3];
    left.append(&mut right);
    println!(
        "{target:?} {:?} {left:?} {right:?} {:?} {:?}",
        Vec::from([4_u8, 5]),
        left.first(),
        left.last()
    );
    let mut counter = 0;
    let mut filled = [0; 4];
    filled.fill_with(|| {
        counter += 1;
        counter
    });
    let mut rotated = [1, 2, 3, 4];
    rotated.rotate_right(1);
    println!(
        "{filled:?} {rotated:?} {:?} {:?}",
        rotated.split_first(),
        rotated.split_last()
    );
}
