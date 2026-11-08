//! Covers: fixtures::slice_partition_point, fixtures::slice_chunks_exact_mut,
//! fixtures::slice_pattern_test, fixtures::array_from_fn, fixtures::vec_slices,
//! fixtures::splice_drain, fixtures::slice_ranges.
//! Slices, arrays and vectors: slice patterns, a partition point's probes in Rust's order, exact
//! mutable chunks either way, `array::from_fn` at each index in order, a vector's in-place
//! methods, `splice` and `drain`; and ranges of slices and text, with the panics of those that
//! name nothing whole (indexing checks start, end, order; `drain` checks the end first).

use std::collections::VecDeque;
use std::ops::{Range, RangeInclusive};

use crate::kit::Tick;

#[derive(Clone, Debug, PartialEq)]
struct Point {
    x: i32,
    y: i32,
}

#[derive(Eq, Ord, PartialEq, PartialOrd)]
struct SearchKey(i32);

impl Drop for SearchKey {
    fn drop(&mut self) {
        println!("drop key {}", self.0);
    }
}

fn shape(values: &[i32]) -> String {
    match values {
        [] => "empty".to_owned(),
        [single] => format!("single: {single}"),
        [first, second] => format!("pair: {first}, {second}"),
        [first, .., last] if values.len() > 4 => format!("first {first} last {last}"),
        [first, rest @ ..] => format!("first {first} with {} rest", rest.len()),
    }
}

fn doubled<const N: usize>() -> [usize; N] {
    std::array::from_fn(|index| index * 2)
}

#[expect(
    clippy::chunks_exact_to_as_chunks,
    reason = "the dynamically sized `chunks_exact_mut`"
)]
fn arrays() {
    for values in [&[][..], &[1], &[1, 2], &[1, 2, 3], &[1, 2, 3, 4, 5]] {
        println!("{}", shape(values));
    }
    let values = [1, 2, 3, 4, 5, 6];
    let mut compared = Vec::new();
    let point = values.partition_point(|value| {
        compared.push(*value);
        *value < 4
    });
    println!(
        "{point} {compared:?} empty {}",
        [0i32; 0].partition_point(|_| true)
    );
    let mut bytes = [1_u8, 2, 3, 4, 5, 6, 7, 8];
    let chunks = bytes.chunks_exact_mut(3);
    println!("{}", chunks.len());
    for chunk in chunks.rev() {
        println!("{chunk:?}");
        chunk.reverse();
    }
    println!("{bytes:?}");
    let squares: [usize; 5] = std::array::from_fn(|index| index * index);
    let mut calls = 0;
    let counted: [String; 3] = std::array::from_fn(|index| {
        calls += 1;
        format!("{index}:{calls}")
    });
    println!(
        "{squares:?} {counted:?} {calls} {:?} {:?}",
        doubled::<4>(),
        doubled::<0>()
    );
    let tag = Tick(9);
    let tagged: [String; 2] = std::array::from_fn(move |index| format!("{}-{index}", tag.0));
    let ticks: [Tick; 3] = std::array::from_fn(|index| Tick(u8::try_from(index).unwrap_or(0)));
    println!("{tagged:?} made {}", ticks.len());
}

fn vectors() {
    let mut points = vec![
        Point { x: 1, y: 2 },
        Point { x: 3, y: 4 },
        Point { x: 3, y: 9 },
    ];
    for point in points.iter_mut() {
        point.x += 10;
    }
    points.retain_mut(|point| {
        point.y += 1;
        point.y != 5
    });
    points.dedup_by(|left, right| left.x == right.x);
    println!("{points:?}");
    let mut nested = vec![vec![1], vec![2], vec![3, 4]];
    nested.dedup_by_key(|value| {
        value.push(9);
        value.len()
    });
    if let Some((first, rest)) = points.split_first_mut() {
        first.x = 0;
        println!("{nested:?} rest {}", rest.len());
    }
    points.resize(3, Point { x: 7, y: 7 });
    points.fill(Point { x: 8, y: 9 });
    println!("{points:?}");
    points.clone_from_slice(&[
        Point { x: 1, y: 1 },
        Point { x: 2, y: 2 },
        Point { x: 3, y: 3 },
    ]);
    if let Some(middle) = points.get_mut(1..) {
        middle[0].x = 20;
    }
    println!("{points:?}");
    let mut numbers = vec![5, 3, 8, 1];
    numbers.sort_unstable_by_key(|number| -*number);
    println!("{numbers:?} {:?}", numbers.get(1..3));
    println!(
        "{:?}",
        numbers.binary_search_by_key(&SearchKey(3), |number| SearchKey(*number))
    );
    println!(
        "{} {}",
        numbers.starts_with(&[8, 5]),
        numbers.ends_with(&[1])
    );
    numbers.fill(4);
    numbers.resize_with(6, || 9);
    println!("{numbers:?} {:?}", [1, 2].repeat(2));
    numbers.splice(1..3, [7, 8, 9]);
    let removed: Vec<i32> = numbers.splice(..2, [0]).collect();
    println!("splice {removed:?} {numbers:?}");
    let mut words = vec!["a".to_owned(), "b".to_owned(), "c".to_owned()];
    let first = words.splice(1.., ["x".to_owned(), "y".to_owned()]).next();
    println!("partial {first:?} {words:?}");
    let drained: Vec<i32> = numbers.drain(1..3).collect();
    numbers.drain(..1);
    println!("drain {drained:?} {numbers:?}");
}

fn values() -> Vec<u8> {
    vec![1, 2, 3, 4, 5]
}

fn span(start: usize, end: usize) -> Range<usize> {
    start..end
}

fn span_inclusive(start: usize, end: usize) -> RangeInclusive<usize> {
    start..=end
}

fn ranges() {
    let mut spent = 1..=2;
    spent.next();
    spent.next();
    println!(
        "{:?} {:?} {:?}",
        &values()[spent.clone()],
        spent,
        &"abcd"[spent.clone()]
    );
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

pub fn main() {
    arrays();
    vectors();
    ranges();
}

pub fn panic_case_from_fn_drops_made() {
    let _ticks: [Tick; 4] = std::array::from_fn(|index| {
        if index == 2 {
            panic!("the third");
        }
        Tick(u8::try_from(index).unwrap_or(0))
    });
}

#[expect(
    clippy::chunks_exact_to_as_chunks,
    reason = "`chunks_exact_mut`'s zero-size panic"
)]
pub fn panic_case_chunks_zero_size() {
    let mut values = [1_u8];
    let _ = values.chunks_exact_mut(0);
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
