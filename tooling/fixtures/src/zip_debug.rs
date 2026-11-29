//! `Zip` debug output selected from the concrete iterators passed through generic code.

use std::fmt::Debug;
use std::iter::Zip;

#[derive(Debug)]
struct Steps {
    next: u8,
    end: u8,
}

impl Iterator for Steps {
    type Item = u8;

    fn next(&mut self) -> Option<Self::Item> {
        if self.next == self.end {
            return None;
        }
        let value = self.next;
        self.next += 1;
        Some(value)
    }
}

fn written<Left: Iterator + Debug, Right: Iterator + Debug>(zipped: &Zip<Left, Right>) -> String {
    format!("{zipped:?}")
}

pub fn main() {
    let left = [1u8, 2];
    let right = [3u8, 4];
    println!("{}", written(&left.iter().zip(right.iter())));
    println!(
        "{}",
        written(&(Steps { next: 1, end: 3 }).zip(Steps { next: 5, end: 7 }))
    );
}
