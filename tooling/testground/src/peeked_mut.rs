//! Covers: fixtures::peekable_peek_mut.
//!
//! `Peekable::peek_mut`: a mutable reference to the item it peeks at, which the next `next`
//! gives as it was changed, and an iterator's own `next` that tracks its caller, which `peek_mut`
//! reaches where the standard library calls it.

/// Yields nothing; its own `next` panics where it is called.
pub struct Tracked;

impl Iterator for Tracked {
    type Item = u32;

    #[track_caller]
    #[expect(
        clippy::panic,
        reason = "the fixture panics where `peek_mut` calls its own `next`"
    )]
    fn next(&mut self) -> Option<u32> {
        panic!("next called at {}", std::panic::Location::caller());
    }
}

pub fn main() {
    let mut items = [1_u32, 2, 3].into_iter().peekable();
    if let Some(first) = items.peek_mut() {
        *first *= 10;
    }
    println!("{:?}", items.next());
    println!("{:?}", items.peek_mut().map(|value| *value));
    println!("{:?}", items.collect::<Vec<u32>>());
    let mut empty = std::iter::empty::<u32>().peekable();
    println!("{:?}", empty.peek_mut());
    let mut words = vec![String::from("a"), String::from("b")]
        .into_iter()
        .peekable();
    if let Some(word) = words.peek_mut() {
        word.push('!');
    }
    println!("{:?}", words.collect::<Vec<String>>());
}

pub fn panic_case_peek_mut_reaches_next() {
    let _answer = Tracked.peekable().peek_mut().is_some();
}
