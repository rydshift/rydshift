//! Slices across an island's boundary. An island linked into the program borrows them where
//! the program holds them, and changes a mutable one in place; one with a memory of its own is
//! handed a copy, and what it changes is written back. Either way the function sees, and
//! changes, what Rust's does.

/// Reads through a raw pointer, which sets the function around it aside.
macro_rules! set_aside {
    () => {
        let value = 0_u8;
        let pointer = &value as *const u8;
        let _ = unsafe { pointer.read() };
    };
}

fn total(bytes: &[u8]) -> u64 {
    set_aside!();
    bytes.iter().map(|byte| u64::from(*byte)).sum()
}

fn spread(values: &[i64]) -> i64 {
    set_aside!();
    let low = values.iter().copied().min().unwrap_or(0);
    let high = values.iter().copied().max().unwrap_or(0);
    high.wrapping_sub(low)
}

fn mean(values: &[f64]) -> f64 {
    set_aside!();
    if values.is_empty() {
        return 0.0;
    }
    values.iter().sum::<f64>() / values.len() as f64
}

fn last_letter(letters: &[char]) -> char {
    set_aside!();
    letters
        .iter()
        .rev()
        .copied()
        .find(|letter| letter.is_alphabetic())
        .unwrap_or('?')
}

fn count_set(flags: &[bool]) -> u32 {
    set_aside!();
    flags.iter().filter(|flag| **flag).count() as u32
}

fn widest(text: &str) -> u32 {
    set_aside!();
    text.chars().map(char::len_utf8).max().unwrap_or(0) as u32
}

fn common(left: &[u16], right: &[u16]) -> u32 {
    set_aside!();
    left.iter().filter(|value| right.contains(value)).count() as u32
}

fn halve(values: &mut [f32]) {
    set_aside!();
    for value in values.iter_mut() {
        *value /= 2.0;
    }
}

fn scale(values: &mut [u32], by: u32) {
    set_aside!();
    for value in values.iter_mut() {
        *value *= by;
    }
}

fn shout(letters: &mut [char]) {
    set_aside!();
    for letter in letters.iter_mut() {
        *letter = letter.to_ascii_uppercase();
    }
}

fn double_each(values: &mut [u32]) {
    set_aside!();
    for value in values.iter_mut() {
        assert!(*value < 100, "the value {value} is too large");
        *value *= 2;
    }
}

/// Gives back what crosses only as bytes, so its slice crosses as bytes too.
fn labelled(values: &[u8], label: &str) -> String {
    set_aside!();
    format!("{label}: {values:?}")
}

/// Says what it holds when it is dropped.
struct Holder {
    values: Vec<u32>,
}

impl Drop for Holder {
    fn drop(&mut self) {
        println!("dropped holding {:?}", self.values);
    }
}

pub fn main() {
    let bytes = vec![1_u8, 2, 250, 255];
    println!("total: {}", total(&bytes));
    println!("total of a part: {}", total(&bytes[1..3]));
    println!("total of none: {}", total(&[]));
    println!("spread: {}", spread(&[i64::MIN, 7, i64::MAX]));
    println!("spread of none: {}", spread(&[]));
    println!("mean: {}", mean(&[1.5, 2.25, -0.75]));
    println!("mean of none: {}", mean(&[]));
    let letters = ['a', '\u{e9}', '7', '\u{1f600}'];
    println!("last letter: {:?}", last_letter(&letters));
    println!("last letter of a part: {:?}", last_letter(&letters[..1]));
    println!("last letter of none: {:?}", last_letter(&[]));
    println!("set: {}", count_set(&[true, false, true, true]));
    println!("widest: {}", widest("caf\u{e9} \u{1f600}"));
    println!("widest of none: {}", widest(""));
    println!("common: {}", common(&[1, 2, 3, 4], &[4, 2, 9]));
    let mut floats = [3.0_f32, -1.5, 0.25];
    halve(&mut floats);
    println!("halve: {floats:?}");
    let mut numbers = vec![1_u32, 2, 3, 4, 5];
    scale(&mut numbers, 3);
    println!("scale: {numbers:?}");
    scale(&mut numbers[1..4], 10);
    println!("scale a part: {numbers:?}");
    let mut counts = [7_u32, 8, 9];
    scale(&mut counts[..2], 2);
    println!("scale an array's part: {counts:?}");
    let mut none: [u32; 0] = [];
    scale(&mut none, 2);
    println!("scale none: {none:?}");
    let mut word = ['r', '\u{e9}', 's', 'u'];
    shout(&mut word);
    println!("shout: {word:?}");
    println!("{}", labelled(&bytes[..2], "first"));
}

pub fn panic_case_what_a_slice_had_changed_before_a_panic_stays_changed() {
    let mut holder = Holder {
        values: vec![1, 2, 300, 4],
    };
    double_each(&mut holder.values[..2]);
    println!("after the first: {:?}", holder.values);
    double_each(&mut holder.values);
    println!("never printed");
}
