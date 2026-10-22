//! `usize` and `isize` values past 2^53, which a JavaScript number cannot hold: computed,
//! compared, formatted, hashed, parsed and kept in collections as Rust's are.

use std::collections::{BTreeMap, HashMap};
use std::hash::{DefaultHasher, Hash, Hasher};

/// The first `usize` past what a number holds exactly.
pub fn big() -> usize {
    9_007_199_254_740_993
}

/// A sum of large values, which overflows only past `usize::MAX`.
pub fn summed(values: &[usize]) -> usize {
    values.iter().sum()
}

/// `value` hashed by the standard library's hasher.
pub fn hashed(value: usize) -> u64 {
    let mut hasher = DefaultHasher::new();
    value.hash(&mut hasher);
    hasher.finish()
}

/// The values just below and above `value`, as wrapping arithmetic gives them.
pub fn around(value: usize) -> (usize, usize) {
    (value.wrapping_sub(1), value.wrapping_add(1))
}

pub fn main() {
    let value = big();
    println!("{value} {:x} {value:>24}", value);
    println!("{:?}", around(value));
    println!("{:?}", around(usize::MAX));
    println!("{}", summed(&[value, value, 1 << 60]));
    println!("{}", value.count_ones());
    println!("{:?}", value.checked_mul(4096));
    println!("{:?}", value.checked_mul(1 << 20));
    println!("{}", hashed(value) == hashed(9_007_199_254_740_992));
    println!("{}", hashed(value));
    let parsed: usize = "18446744073709551614".parse().unwrap_or(0);
    println!("{parsed} {}", parsed / 3);
    let signed: isize = -9_007_199_254_740_993;
    println!("{signed} {} {}", signed.abs(), signed.rem_euclid(1 << 40));
    println!("{} {}", isize::MIN, isize::MAX);
    let mut counts: HashMap<usize, &str> = HashMap::new();
    counts.insert(value, "past");
    counts.insert(value - 1, "at");
    let mut keys: Vec<usize> = counts.keys().copied().collect();
    keys.sort_unstable();
    println!("{keys:?} {:?}", counts.get(&value));
    let ordered: BTreeMap<usize, usize> = (0..4).map(|step| (value * step, step)).collect();
    println!("{ordered:?}");
    let mut values = vec![value, usize::MAX];
    values.push(0);
    println!("{} {:?}", values.len(), values.iter().max());
    println!("{}", value as f64);
    println!("{}", u64::try_from(value).map_or(0, |wide| wide + 1));
    println!("{:?}", u32::try_from(value));
}

pub fn panic_case_overflow() {
    println!("{}", summed(&[usize::MAX, 1]));
}

pub fn panic_case_negation() {
    let minimum = isize::MIN;
    println!("{}", -std::hint::black_box(minimum));
}
