//! Ranges of slices and text, and the panics of the ones that name nothing whole: indexing checks
//! the start, then the end, then their order, while `drain` and its kin check the end first, as
//! `slice::range` does. An inclusive range that is spent names nothing.

use std::collections::VecDeque;
use std::ops::{Range, RangeInclusive};

fn values() -> Vec<u8> {
    vec![1, 2, 3, 4, 5]
}

/// A range from `start` to `end`, which may run backwards.
fn span(start: usize, end: usize) -> Range<usize> {
    start..end
}

fn span_inclusive(start: usize, end: usize) -> RangeInclusive<usize> {
    start..=end
}

pub fn main() {
    let mut spent = 1..=2;
    spent.next();
    spent.next();
    println!("{:?} {:?}", &values()[spent.clone()], spent);
    println!("{:?}", &"abcd"[spent.clone()]);
    println!("{:?}", values().drain(spent.clone()).collect::<Vec<_>>());
    println!(
        "{:?} {:?}",
        values().get(spent.clone()),
        "abcd".get(spent.clone())
    );
    println!("{:?} {:?}", values().get(7..9), "abc".get(1..=3));
    println!("{:?} {:?}", &values()[1..=3], &"héllo"[..=2]);
    let mut text = String::from("héllo");
    let drained: String = text.drain(1..3).collect();
    println!("{drained:?} {text:?}");
}

pub fn panic_case_start_past_length() {
    let _ = &values()[7..9];
}

pub fn panic_case_start_past_length_before_end() {
    let _ = &values()[span(6, 2)];
}

pub fn panic_case_start_past_end() {
    let _ = &values()[span(3, 1)];
}

pub fn panic_case_inclusive_end_at_length() {
    let _ = &values()[1..=5];
}

pub fn panic_case_inclusive_start_past_length() {
    let _ = &values()[span_inclusive(6, 5)];
}

pub fn panic_case_from_past_length() {
    let _ = &values()[6..];
}

pub fn panic_case_to_inclusive_past_length() {
    let _ = &values()[..=5];
}

pub fn panic_case_drain_start_past_length() {
    let _ = values().drain(span(6, 5));
}

pub fn panic_case_drain_end_first() {
    let _ = values().drain(7..9);
}

pub fn panic_case_drain_inclusive() {
    let _ = values().drain(1..=5);
}

pub fn panic_case_deque_drain() {
    let _ = VecDeque::from(values()).drain(span(6, 5));
}

pub fn panic_case_text_inclusive_end() {
    let _ = &"abc"[1..=3];
}

pub fn panic_case_text_inclusive_start() {
    let _ = &"abc"[4..=9];
}

pub fn panic_case_text_drain_start() {
    let _ = String::from("é").drain(1..2);
}

pub fn panic_case_text_drain_end() {
    let _ = String::from("é").drain(0..1);
}

pub fn panic_case_text_drain_past() {
    let _ = String::from("ab").drain(1..3);
}
