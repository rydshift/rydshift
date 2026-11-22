//! Covers: fixtures::bounded_range_loops.
//!
//! A range of integers or `char`s handed to generic code that holds a range of its parameter: a
//! `for` loop over it through the bound that makes it an iterator, its other methods through that
//! bound, the range lent mutably and given back, and an inclusive range's exhaustion kept across.

use std::fmt::Debug;
use std::ops::{Range, RangeFrom, RangeInclusive};

fn looped<T: Debug>(range: Range<T>) -> Vec<String>
where
    Range<T>: Iterator<Item = T>,
{
    let mut seen = Vec::new();
    for value in range {
        seen.push(format!("{value:?}"));
    }
    seen
}

fn looped_inclusive<T: Debug>(range: RangeInclusive<T>) -> Vec<String>
where
    RangeInclusive<T>: Iterator<Item = T>,
{
    let mut seen = Vec::new();
    for value in range {
        seen.push(format!("{value:?}"));
    }
    seen
}

/// The first two a range gives, then the rest, through its bound.
fn stepped<T: Debug>(mut range: Range<T>) -> (Option<T>, Option<T>, (usize, Option<usize>), usize)
where
    Range<T>: Iterator<Item = T>,
{
    let first = range.next();
    let third = range.nth(1);
    (first, third, range.size_hint(), range.count())
}

fn taken<T: Debug>(range: RangeFrom<T>) -> Vec<T>
where
    RangeFrom<T>: Iterator<Item = T>,
{
    range.take(3).collect()
}

/// The range, given back once its first is taken.
fn advanced<T>(mut range: RangeInclusive<T>) -> RangeInclusive<T>
where
    RangeInclusive<T>: Iterator<Item = T>,
{
    let _first = range.next();
    range
}

fn moved<T: Clone>(range: &mut Range<T>, start: &T) {
    range.start = start.clone();
}

fn ends<T: Debug>(range: Range<T>) -> String {
    format!("{:?}..{:?}", range.start, range.end)
}

pub fn main() {
    println!("{:?}", looped(1_u8..4));
    println!("{:?}", looped(-3_i64..-1));
    println!("{:?}", looped('a'..'d'));
    println!("{:?}", looped(5_u16..5));
    println!("{:?}", looped_inclusive(1_u8..=4));
    println!("{:?}", looped_inclusive(253_u8..=255));
    println!("{:?}", looped_inclusive('x'..='z'));
    println!("{:?}", stepped(10_u32..20));
    println!("{:?}", stepped(0_i8..2));
    println!("{:?}", taken(7_u64..));
    let last = advanced(255_u8..=255);
    println!("{last:?} {} {:?}", last.is_empty(), last.clone().next());
    let mut later = advanced(1_u8..=3);
    println!("{later:?}");
    let next = later.next();
    println!("{next:?} {later:?}");
    let mut window = 1_u32..9;
    moved(&mut window, &4);
    println!("{window:?}");
    let next = window.next();
    println!("{next:?} {window:?}");
    println!("{}", ends(2_u8..6));
}
