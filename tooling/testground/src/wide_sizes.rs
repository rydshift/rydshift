//! Covers: fixtures_bigint::beyond_numbers, fixtures_bigint::integer_crossings,
//! fixtures_bigint::room_by_bytes.
//! `usize` and `isize` past 2^53, which a JavaScript number cannot hold: computed, compared,
//! formatted, hashed, parsed and kept in collections as Rust's are; integers the runtime counts
//! in crossing into a program that holds them wider; and room asked for a count that fits a
//! `usize` but whose bytes do not fit an `isize`. The bigint strategy builds these with every
//! `usize` a bigint.

use std::collections::{BTreeMap, HashMap, VecDeque};
use std::hash::{DefaultHasher, Hash, Hasher};

fn summed(values: &[usize]) -> usize {
    values.iter().sum()
}

fn hashed(value: usize) -> u64 {
    let mut hasher = DefaultHasher::new();
    value.hash(&mut hasher);
    hasher.finish()
}

pub fn main() {
    let value: usize = 9_007_199_254_740_993;
    println!(
        "{value} {value:x} {value:>24} {:?} {:?}",
        (value.wrapping_sub(1), value.wrapping_add(1)),
        usize::MAX.wrapping_add(1)
    );
    println!(
        "{} {} {:?} {:?}",
        summed(&[value, value, 1 << 60]),
        value.count_ones(),
        value.checked_mul(4096),
        value.checked_mul(1 << 20)
    );
    println!(
        "{} {}",
        hashed(value) == hashed(9_007_199_254_740_992),
        hashed(value)
    );
    let parsed: usize = "18446744073709551614".parse().unwrap_or(0);
    let signed: isize = -9_007_199_254_740_993;
    println!(
        "{parsed} {} {signed} {} {} {} {}",
        parsed / 3,
        signed.abs(),
        signed.rem_euclid(1 << 40),
        isize::MIN,
        isize::MAX
    );
    let counts: HashMap<usize, &str> = HashMap::from([(value, "past"), (value - 1, "at")]);
    let mut keys: Vec<usize> = counts.keys().copied().collect();
    keys.sort_unstable();
    let ordered: BTreeMap<usize, usize> = (0..4).map(|step| (value * step, step)).collect();
    println!("{keys:?} {:?} {ordered:?}", counts.get(&value));
    let mut values = vec![value, usize::MAX];
    values.push(0);
    println!(
        "{} {:?} {} {} {:?}",
        values.len(),
        values.iter().max(),
        value as f64,
        u64::try_from(value).map_or(0, |wide| wide + 1),
        u32::try_from(value)
    );
    let mut keyed = vec!["bbb", "a", "cc"];
    keyed.sort_by_key(|text| text.len());
    println!(
        "{keyed:?} {:?} {:?}",
        (0..10).step_by(3).collect::<Vec<usize>>(),
        "aé€".char_indices().collect::<Vec<(usize, char)>>()
    );
    println!("{}", Vec::<u64>::with_capacity(4).capacity());
}

pub fn panic_case_overflow() {
    println!("{}", summed(&[usize::MAX, 1]));
}

pub fn panic_case_negation() {
    println!("{}", -std::hint::black_box(isize::MIN));
}

#[expect(
    clippy::reserve_after_initialization,
    reason = "a reserve of an empty vector past what can be laid out is what panics"
)]
pub fn panic_case_vector_reserve_by_bytes() {
    let mut huge: Vec<u64> = Vec::new();
    huge.reserve(usize::MAX / 4);
}

pub fn panic_case_deque_with_capacity_by_bytes() {
    let deque: VecDeque<u64> = VecDeque::with_capacity(usize::MAX / 4);
    println!("{}", deque.capacity());
}
