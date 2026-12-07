//! Covers: fixtures_islands::island_random.
//! Randomness inside an island: the standard library's keys for a `HashMap`, and getrandom 0.2,
//! 0.3 and 0.4 filling nothing, a few bytes, and more than the host makes at a time.

use crate::aside::set_aside;

/// How many times each word is in `text`, through a map keyed at random, sorted.
fn word_counts(text: &str) -> Vec<(String, u32)> {
    set_aside!();
    let mut counts = std::collections::HashMap::new();
    for word in text.split_whitespace() {
        *counts.entry(word.to_owned()).or_insert(0_u32) += 1;
    }
    let mut counted: Vec<(String, u32)> = counts.into_iter().collect();
    counted.sort();
    counted
}

/// Whether `bytes` is empty or one of its last 64 is not zero.
fn filled(bytes: &[u8]) -> bool {
    bytes.is_empty() || bytes.iter().rev().take(64).any(|byte| *byte != 0)
}

/// Fills `length` bytes from each version of getrandom.
fn fill_each(length: usize) -> [Result<bool, String>; 3] {
    set_aside!();
    let mut bytes = vec![0_u8; length];
    let two = getrandom_two::getrandom(&mut bytes).map(|()| filled(&bytes));
    bytes.fill(0);
    let three = getrandom_three::fill(&mut bytes).map(|()| filled(&bytes));
    bytes.fill(0);
    let four = getrandom::fill(&mut bytes).map(|()| filled(&bytes));
    [
        two.map_err(|error| error.to_string()),
        three.map_err(|error| error.to_string()),
        four.map_err(|error| error.to_string()),
    ]
}

/// Whether getrandom 0.4's words are not both zero.
fn words() -> Result<bool, String> {
    set_aside!();
    match (getrandom::u64(), getrandom::u32()) {
        (Ok(first), Ok(second)) => Ok(first != 0 || second != 0),
        (Err(error), _) | (_, Err(error)) => Err(error.to_string()),
    }
}

pub fn main() {
    println!("{:?}", word_counts("the cat saw the other cat"));
    for length in [0, 64, 100_000] {
        println!("{length} bytes: {:?}", fill_each(length));
    }
    println!("words: {:?}", words());
}
