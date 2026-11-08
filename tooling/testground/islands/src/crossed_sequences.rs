//! Covers: fixtures_islands::island_bytes, fixtures_islands::island_text,
//! fixtures_islands::island_slices.
//! Sequences across an island's boundary, short and long (a long one grows the island's
//! memory under what was read of it before): bytes, numbers, flags, chars and floats as slices
//! and owned vectors, vectors of vectors and of strings; text owned and borrowed, in and out,
//! UTF-16 in the program and UTF-8 in the island and the same text in both, borrowed back
//! through a lifetime, in tuples and options; and mutable slices the island changes, in place
//! or written back, a panic part way through included.

use crate::aside::set_aside;

fn sum(bytes: &[u8]) -> u64 {
    set_aside!();
    bytes.iter().map(|byte| u64::from(*byte)).sum()
}

fn reversed(bytes: Vec<u8>) -> Vec<u8> {
    set_aside!();
    bytes.into_iter().rev().collect()
}

fn filled(length: u32, seed: u8) -> Vec<u8> {
    set_aside!();
    (0..length)
        .map(|index| (index as u8).wrapping_mul(31).wrapping_add(seed))
        .collect()
}

fn checksum(bytes: &[u8]) -> u64 {
    set_aside!();
    bytes.iter().fold(0xcbf2_9ce4_8422_2325, |hash: u64, byte| {
        (hash ^ u64::from(*byte)).wrapping_mul(0x0100_0000_01b3)
    })
}

fn doubled(numbers: &[u32]) -> Vec<u32> {
    set_aside!();
    numbers
        .iter()
        .map(|number| number.wrapping_mul(2))
        .collect()
}

fn reversed_numbers(mut numbers: Vec<u32>) -> Vec<u32> {
    set_aside!();
    numbers.reverse();
    numbers
}

fn widest(numbers: Vec<i64>) -> i64 {
    set_aside!();
    numbers.into_iter().max().unwrap_or(i64::MIN)
}

fn spread(values: &[i64]) -> i64 {
    set_aside!();
    values
        .iter()
        .copied()
        .max()
        .unwrap_or(0)
        .wrapping_sub(values.iter().copied().min().unwrap_or(0))
}

fn mean(values: &[f64]) -> f64 {
    set_aside!();
    if values.is_empty() {
        0.0
    } else {
        values.iter().sum::<f64>() / values.len() as f64
    }
}

fn halves(numbers: Vec<f64>) -> Vec<f64> {
    set_aside!();
    numbers.into_iter().map(|number| number / 2.0).collect()
}

fn lengths(words: &[String]) -> Vec<u32> {
    set_aside!();
    words.iter().map(|word| word.len() as u32).collect()
}

fn words(text: &str) -> Vec<String> {
    set_aside!();
    text.split_whitespace().map(str::to_owned).collect()
}

fn flattened(rows: Vec<Vec<u16>>) -> Vec<u16> {
    set_aside!();
    rows.into_iter().flatten().collect()
}

fn chunked(numbers: &[u16], size: u32) -> Vec<Vec<u16>> {
    set_aside!();
    numbers
        .chunks(size.max(1) as usize)
        .map(<[u16]>::to_vec)
        .collect()
}

fn common(left: &[u16], right: &[u16]) -> u32 {
    set_aside!();
    left.iter().filter(|value| right.contains(value)).count() as u32
}

fn count_true(flags: &[bool]) -> u32 {
    set_aside!();
    flags.iter().filter(|flag| **flag).count() as u32
}

fn letters(text: &str) -> Vec<char> {
    set_aside!();
    text.chars().collect()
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

fn owned_borrow(numbers: &Vec<u8>, text: &String) -> u32 {
    set_aside!();
    (numbers.capacity().min(numbers.len()) + text.capacity().min(text.len())) as u32
}

fn length(text: &str) -> u32 {
    set_aside!();
    text.len() as u32
}

fn measured(text: &str) -> (u32, u32, u32) {
    set_aside!();
    (
        text.len() as u32,
        text.chars().count() as u32,
        text.chars().map(char::len_utf8).max().unwrap_or(0) as u32,
    )
}

fn shout(text: String) -> String {
    set_aside!();
    text.to_uppercase()
}

fn reversed_text(text: &str) -> String {
    set_aside!();
    text.chars().rev().collect()
}

fn first_word(text: &str) -> &str {
    set_aside!();
    text.split(' ').next().unwrap_or("")
}

fn bytes_of(text: &str) -> String {
    set_aside!();
    text.bytes()
        .map(|byte| format!("{byte:02x}"))
        .collect::<Vec<String>>()
        .join(" ")
}

fn joined(left: &str, separator: char, right: String) -> String {
    set_aside!();
    format!("{left}{separator}{right}")
}

fn repeated(text: &str, times: u32) -> String {
    set_aside!();
    text.repeat(times as usize)
}

fn has(text: &str, letter: char) -> bool {
    set_aside!();
    text.contains(letter)
}

fn greeting() -> String {
    set_aside!();
    "gr\u{fc}\u{df} dich, \u{1F30D}".to_owned()
}

fn constant() -> &'static str {
    set_aside!();
    "a string of the island's own"
}

fn longer<'text>(left: &'text str, right: &'text str) -> &'text str {
    set_aside!();
    if right.len() > left.len() {
        right
    } else {
        left
    }
}

fn split_halves(text: &str) -> (&str, &str) {
    set_aside!();
    let mut middle = text.len() / 2;
    while !text.is_char_boundary(middle) {
        middle += 1;
    }
    text.split_at(middle)
}

fn first_of(words: &[String]) -> Option<&str> {
    set_aside!();
    words.first().map(String::as_str)
}

fn counted(pair: (&str, &[u8]), extra: Option<&String>, count: Option<&u32>) -> (u32, u32, u32) {
    set_aside!();
    (
        (pair.0.len() + pair.1.len()) as u32,
        extra.map_or(0, |text| text.len() as u32),
        count.copied().unwrap_or(0),
    )
}

fn said(text: &str) {
    set_aside!();
    println!("the island was told: {text:?}");
}

fn labelled(values: &[u8], label: &str) -> String {
    set_aside!();
    format!("{label}: {values:?}")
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

fn shout_letters(letters: &mut [char]) {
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

/// Says what it holds when it is dropped.
struct Holder {
    values: Vec<u32>,
}

impl Drop for Holder {
    fn drop(&mut self) {
        println!("dropped holding {:?}", self.values);
    }
}

fn bytes() {
    println!(
        "{} {} {:?} {:?} {:?} {} {}",
        sum(&[]),
        sum(&[1, 2, 3, 255]),
        reversed(vec![1, 2, 3]),
        reversed(Vec::new()),
        filled(10, 7),
        checksum(&[]),
        checksum(b"hello")
    );
    let megabytes = filled(3_000_000, 1);
    println!(
        "{} {} {}",
        megabytes.len(),
        sum(&megabytes),
        checksum(&megabytes)
    );
    let back = reversed(megabytes);
    println!(
        "{} {:?} {:?} {:?}",
        back.len(),
        back.first(),
        back.last(),
        filled(4, 0)
    );
    println!(
        "{:?} {:?} {:?}",
        doubled(&[0, 1, 0x7FFF_FFFF, 0x8000_0000, u32::MAX]),
        reversed_numbers(vec![0, 1, u32::MAX, 42]),
        reversed_numbers(Vec::new())
    );
    println!(
        "{} {} {} {} {}",
        widest(vec![1, i64::MAX, -5]),
        widest(Vec::new()),
        spread(&[i64::MIN, 7, i64::MAX]),
        spread(&[]),
        mean(&[1.5, 2.25, -0.75])
    );
    println!(
        "{:?} {:?} {:?}",
        halves(vec![1.0, -0.0, f64::INFINITY, 5e-324]),
        lengths(&[
            String::from("one"),
            String::new(),
            String::from("gr\u{fc}n")
        ]),
        words("  the quick\tbrown\nfox  ")
    );
    println!(
        "{:?} {:?} {:?} {:?}",
        words(""),
        flattened(vec![vec![1, 2], Vec::new(), vec![3]]),
        chunked(&[1, 2, 3, 4, 5], 2),
        chunked(&[1, 2], 0)
    );
    let letter_slice = ['a', '\u{e9}', '7', '\u{1f600}'];
    println!(
        "{} {} {:?} {:?} {:?} {:?}",
        common(&[1, 2, 3, 4], &[4, 2, 9]),
        count_true(&[true, false, true]),
        letters("a\u{e9}\u{1F600}"),
        last_letter(&letter_slice),
        last_letter(&letter_slice[..1]),
        last_letter(&[])
    );
    println!("{}", owned_borrow(&vec![1, 2, 3], &String::from("held")));
}

fn text() {
    for text in [
        "",
        "two words",
        "caf\u{e9}",
        "\u{1F600} grin",
        "nul\0inside",
        "\u{feff}marked",
        "line\nbreak\ttab",
        "\u{10FFFF}\u{E000}\u{D7FF}",
        "\u{65}\u{301} combining",
    ] {
        println!(
            "{text:?} {} {:?} {:?} {:?} {}",
            length(text),
            measured(text),
            first_word(text),
            reversed_text(text),
            bytes_of(text)
        );
    }
    println!(
        "{} {} {:?} {:?}",
        shout(String::from("stra\u{df}e")),
        joined("left", '\u{2192}', String::from("right")),
        repeated("ab", 3),
        repeated("ab", 0)
    );
    println!(
        "{} {} {} {} {}",
        length(&repeated("\u{1F600}x", 40_000)),
        has("caf\u{e9}", '\u{e9}'),
        has("cafe", '\u{e9}'),
        greeting(),
        constant()
    );
    println!(
        "{:?} {:?} {:?} {:?} {:?}",
        longer("ab", "abc"),
        longer("same", "size"),
        split_halves("abcd"),
        split_halves("a\u{e9}b"),
        split_halves("")
    );
    let extra = String::from("extra");
    println!(
        "{:?} {:?} {:?} {:?}",
        first_of(&[String::from("one"), String::from("two")]),
        first_of(&[]),
        counted(("ab", &[1, 2, 3]), Some(&extra), Some(&7)),
        counted(("", &[]), None, None)
    );
    said("hello");
    said("");
    let mut built = String::new();
    for index in 0..5 {
        built = joined(&built, '-', index.to_string());
    }
    println!("{built}");
}

fn slices() {
    let mut floats = [3.0_f32, -1.5, 0.25];
    halve(&mut floats);
    let mut numbers = vec![1_u32, 2, 3, 4, 5];
    scale(&mut numbers, 3);
    scale(&mut numbers[1..4], 10);
    let mut counts = [7_u32, 8, 9];
    scale(&mut counts[..2], 2);
    let mut none: [u32; 0] = [];
    scale(&mut none, 2);
    let mut word = ['r', '\u{e9}', 's', 'u'];
    shout_letters(&mut word);
    let bytes = [1_u8, 2, 250, 255];
    println!(
        "{floats:?} {numbers:?} {counts:?} {none:?} {word:?} {} {}",
        sum(&bytes[1..3]),
        labelled(&bytes[..2], "first")
    );
}

pub fn main() {
    bytes();
    text();
    slices();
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
