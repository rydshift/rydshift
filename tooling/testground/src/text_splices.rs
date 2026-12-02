//! Covers: fixtures::string_splices.
//! Text spliced in place and boxed, bytes compared without their case, and the order and hash an
//! `io::ErrorKind` derives, which is where `ErrorKind` declares each kind.

use std::collections::BTreeSet;
use std::fmt::Debug;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::io::ErrorKind;
use std::num::FpCategory;

fn shown<T: Debug>(value: &T) {
    println!("shown {value:?}");
}

fn hashed<T: Hash>(value: &T) -> u64 {
    let mut hasher = DefaultHasher::new();
    value.hash(&mut hasher);
    hasher.finish()
}

fn largest<T: Ord + Copy>(values: &[T]) -> Option<T> {
    values.iter().copied().max()
}

fn bytes_without_case() {
    let pairs: [(&[u8], &[u8]); 5] = [
        (b"Content-Type", b"content-type"),
        (b"abc", b"abd"),
        (b"abc", b"ab"),
        (b"\xc3\x89t\xc3\xa9", b"\xc3\xa9T\xc3\xa9"),
        (b"[@`{", b"{`@["),
    ];
    for (left, right) in pairs {
        println!(
            "{:?} {:?} {}",
            left,
            right,
            left.eq_ignore_ascii_case(right)
        );
    }
}

fn boxed() {
    let mut text = String::with_capacity(32);
    text.push_str("boxed text");
    let boxed: Box<str> = text.into_boxed_str();
    println!("{boxed} {}", boxed.len());
    let again = boxed.into_string();
    println!("{again} {} {}", again.len(), again.capacity());
}

fn spliced() {
    let mut text = String::from("α is alpha, β is beta");
    println!("{} {}", text.len(), text.capacity());
    let beta = text.find('β').unwrap_or(text.len());
    text.replace_range(..beta, "Α is capital alpha; ");
    println!("{text} {} {}", text.len(), text.capacity());
    text.replace_range(0..2, "A");
    println!("{text} {} {}", text.len(), text.capacity());
    text.replace_range(1..=2, "");
    println!("{text} {} {}", text.len(), text.capacity());
    text.replace_range(text.len().., "!");
    println!("{text} {} {}", text.len(), text.capacity());
    text.replace_range(..=0, "a");
    println!("{text} {} {}", text.len(), text.capacity());
    let mut short = String::from("ab");
    short.replace_range(1..1, "-inserted-");
    println!("{short} {} {}", short.len(), short.capacity());
    short.replace_range(.., "");
    println!("[{short}] {} {}", short.len(), short.capacity());
}

fn kinds() {
    let mut listed = vec![
        ErrorKind::Other,
        ErrorKind::NotFound,
        ErrorKind::WouldBlock,
        ErrorKind::UnexpectedEof,
        ErrorKind::AddrInUse,
        ErrorKind::Interrupted,
        ErrorKind::OutOfMemory,
    ];
    listed.sort();
    println!("{listed:?}");
    println!("{:?}", largest(&listed));
    println!(
        "{} {} {:?}",
        ErrorKind::NotFound < ErrorKind::Other,
        ErrorKind::TimedOut >= ErrorKind::InvalidData,
        ErrorKind::BrokenPipe.cmp(&ErrorKind::BrokenPipe)
    );
    let set: BTreeSet<ErrorKind> = listed.iter().copied().rev().collect();
    println!("{set:?}");
    for kind in [
        ErrorKind::NotFound,
        ErrorKind::Other,
        ErrorKind::Unsupported,
    ] {
        println!("{kind:?} hashes to {}", hashed(&kind));
    }
    shown(&f64::NAN.classify());
    shown(&1.0e-310_f64.classify());
    let categories = [
        0.0_f64.classify(),
        f64::INFINITY.classify(),
        2.5_f64.classify(),
    ];
    for category in categories {
        println!("{category:?} {}", category == FpCategory::Normal);
    }
    println!("{:?}", categories.iter().copied().rev().collect::<Vec<_>>());
}

pub fn main() {
    bytes_without_case();
    boxed();
    spliced();
    kinds();
}

pub fn panic_case_splice_inside_a_character() {
    let mut text = String::from("aβc");
    text.replace_range(2..3, "b");
    println!("{text}");
}

pub fn panic_case_splice_ending_inside_a_character() {
    let mut text = String::from("aβc");
    text.replace_range(0..2, "b");
    println!("{text}");
}

pub fn panic_case_splice_past_the_end() {
    let mut text = String::from("abc");
    text.replace_range(1..4, "b");
    println!("{text}");
}

#[expect(
    clippy::reversed_empty_ranges,
    reason = "the fixture splices a range that ends before it starts"
)]
pub fn panic_case_splice_reversed() {
    let mut text = String::from("abc");
    text.replace_range(2..1, "b");
    println!("{text}");
}

pub fn panic_case_splice_inclusive_end_at_the_maximum() {
    let mut text = String::from("abc");
    text.replace_range(1..=usize::MAX, "b");
    println!("{text}");
}
