//! Covers: fixtures::slice_shapes.
//! Slices as nom and winnow handle them: a slice compared with an array; a type that dereferences
//! to a slice, dropped and read through a bound on `Deref`; the items of a mutable slice of a
//! type parameter mapped by reference; a range handed to code generic over the ranges it takes; and
//! the position of an item past an index, as chrono's time zone parser finds a name.

use std::ops::{Deref, RangeBounds};

#[expect(
    clippy::byte_char_slices,
    reason = "the fixture compares a slice with an array, which a byte string is a reference to"
)]
fn starts_with_pair(input: &[u8]) -> bool {
    input.get(..2).is_some_and(|head| head == [b'a', b'b'])
}

struct Noisy(u8);

impl Drop for Noisy {
    fn drop(&mut self) {
        println!("drop {}", self.0);
    }
}

/// What winnow's `TokenSlice` is: a slice of tokens behind a type of its own.
struct Tokens<T>(Vec<T>);

impl<T> Deref for Tokens<T> {
    type Target = [T];

    fn deref(&self) -> &[T] {
        &self.0
    }
}

fn first_of<D: Deref<Target = [Noisy]>>(tokens: &D) -> Option<u8> {
    tokens.first().map(|token| token.0)
}

fn bumped<T, F: Fn(&mut T) -> u8>(items: &mut [T], bump: F) -> Vec<u8> {
    items.iter_mut().map(bump).collect()
}

fn counted<R: RangeBounds<usize>>(range: R, values: &[u8]) -> usize {
    values
        .iter()
        .enumerate()
        .filter(|(index, _)| range.contains(index))
        .count()
}

fn position_after(values: &[u8], start: usize) -> Option<usize> {
    values[start..].iter().position(|value| *value > 5)
}

pub fn main() {
    println!("{} {}", starts_with_pair(b"abc"), starts_with_pair(b"ba"));
    println!(
        "{:?} {:?}",
        position_after(&[9, 1, 7, 2], 1),
        position_after(&[9, 1], 1)
    );
    let tokens = Tokens(vec![Noisy(1), Noisy(2)]);
    println!("{:?}", first_of(&tokens));
    drop(tokens);
    let mut values = [1_u8, 2, 3];
    println!(
        "{:?}",
        bumped(&mut values, |value| {
            *value += 10;
            *value
        })
    );
    println!("{values:?}");
    let all = [5_u8, 6, 7, 8];
    println!(
        "{} {} {}",
        counted(1..3, &all),
        counted(2.., &all),
        counted(..=0, &all)
    );
}
