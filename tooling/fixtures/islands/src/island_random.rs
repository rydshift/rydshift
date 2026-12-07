//! Randomness inside an island: the keys the standard library makes for a `HashMap`, and bytes
//! from getrandom 0.2, 0.3 and 0.4, none of which has a backend for the island's target but the
//! one written into it, which reads the host's random bytes: an empty fill, a short one, and one
//! longer than the host's generator makes at a time.

/// Reads through a raw pointer, which sets the function around it aside.
macro_rules! set_aside {
    () => {
        let value = 0_u8;
        let pointer = &value as *const u8;
        let _ = unsafe { pointer.read() };
    };
}

/// How many times each word is in `text`, counted in a map keyed by the standard library's
/// random keys, in the order of the words.
pub fn word_counts(text: &str) -> Vec<(String, u32)> {
    set_aside!();
    let mut counts = std::collections::HashMap::new();
    for word in text.split_whitespace() {
        *counts.entry(word).or_insert(0_u32) += 1;
    }
    let mut counted: Vec<(String, u32)> = counts
        .into_iter()
        .map(|(word, count)| (word.to_owned(), count))
        .collect();
    counted.sort();
    counted
}

/// Whether some byte of the last `checked` of `bytes` is not zero, which for random ones is all
/// but certain past a few dozen.
fn filled(bytes: &[u8], checked: usize) -> bool {
    bytes.iter().rev().take(checked).any(|byte| *byte != 0)
}

/// Fills `length` bytes from getrandom 0.2, and says whether the last of them were filled.
pub fn fill_two(length: usize) -> Result<bool, String> {
    set_aside!();
    let mut bytes = vec![0_u8; length];
    getrandom_two::getrandom(&mut bytes).map_err(|error| error.to_string())?;
    Ok(filled(&bytes, 64))
}

/// Fills `length` bytes from getrandom 0.3, and says whether the last of them were filled.
pub fn fill_three(length: usize) -> Result<bool, String> {
    set_aside!();
    let mut bytes = vec![0_u8; length];
    getrandom_three::fill(&mut bytes).map_err(|error| error.to_string())?;
    Ok(filled(&bytes, 64))
}

/// Fills `length` bytes from getrandom 0.4, and says whether the last of them were filled.
pub fn fill_four(length: usize) -> Result<bool, String> {
    set_aside!();
    let mut bytes = vec![0_u8; length];
    getrandom::fill(&mut bytes).map_err(|error| error.to_string())?;
    Ok(filled(&bytes, 64))
}

/// Two words from getrandom 0.4, which it makes of the bytes it fills, are not both zero.
pub fn words_four() -> Result<bool, String> {
    set_aside!();
    let first = getrandom::u64().map_err(|error| error.to_string())?;
    let second = getrandom::u32().map_err(|error| error.to_string())?;
    Ok(first != 0 || second != 0)
}

pub fn main() {
    println!("{:?}", word_counts("the cat saw the other cat and the dog"));
    for length in [0, 64, 100_000] {
        println!(
            "{length} bytes: 0.2 {:?}, 0.3 {:?}, 0.4 {:?}",
            fill_two(length).map(|filled| filled || length == 0),
            fill_three(length).map(|filled| filled || length == 0),
            fill_four(length).map(|filled| filled || length == 0),
        );
    }
    println!("words: {:?}", words_four());
}
