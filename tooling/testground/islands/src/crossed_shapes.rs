//! Covers: fixtures_islands::island_tuples_arrays, fixtures_islands::island_options.
//! Composite values across an island's boundary: tuples to eight fields, nested and with unit
//! fields, arrays of values, of arrays and of strings, empty ones, 128-bit integers; options and
//! results of whatever they hold and however deep, passed on by `?` in translated code; and a
//! `ControlFlow` each way.

use crate::aside::set_aside;
use std::ops::ControlFlow;

fn swapped(pair: (u8, String)) -> (String, u8) {
    set_aside!();
    (pair.1, pair.0)
}

fn sum_of(triple: &(i32, i64, u16)) -> i64 {
    set_aside!();
    i64::from(triple.0) + triple.1 + i64::from(triple.2)
}

fn divided(dividend: u32, divisor: u32) -> (u32, u32) {
    set_aside!();
    (dividend / divisor, dividend % divisor)
}

fn nested(value: ((bool, char), (u8, (i16, String)))) -> (String, (i16, u8), char, bool) {
    set_aside!();
    let ((flag, letter), (byte, (short, text))) = value;
    (text, (short, byte), letter, flag)
}

fn eight(value: (u8, u8, u8, u8, u8, u8, u8, u8)) -> (u8, u8, u8, u8, u8, u8, u8, u8) {
    set_aside!();
    (
        value.7, value.6, value.5, value.4, value.3, value.2, value.1, value.0,
    )
}

fn with_unit(value: ((), u8, ())) -> (u8, ()) {
    set_aside!();
    (value.1 + 1, value.2)
}

fn single(value: (String,)) -> (u32,) {
    set_aside!();
    (value.0.len() as u32,)
}

fn rotated(values: [u8; 4]) -> [u8; 4] {
    set_aside!();
    [values[3], values[0], values[1], values[2]]
}

fn total(values: &[u32; 5]) -> u32 {
    set_aside!();
    values.iter().sum()
}

fn grid(rows: [[u16; 2]; 3]) -> [[u16; 3]; 2] {
    set_aside!();
    [
        [rows[0][0], rows[1][0], rows[2][0]],
        [rows[0][1], rows[1][1], rows[2][1]],
    ]
}

fn names(count: u8) -> [String; 3] {
    set_aside!();
    [
        format!("first of {count}"),
        String::new(),
        "\u{1F600}".to_owned(),
    ]
}

fn none() -> [u8; 0] {
    set_aside!();
    []
}

fn pairs(values: [(u8, bool); 2]) -> Vec<(bool, u8)> {
    set_aside!();
    values.iter().map(|(byte, flag)| (*flag, *byte)).collect()
}

fn squared(value: u128) -> u128 {
    set_aside!();
    value.wrapping_mul(value)
}

fn negated(value: i128) -> i128 {
    set_aside!();
    value.wrapping_neg()
}

fn widened(value: u64) -> (u128, i128) {
    set_aside!();
    (u128::from(value) << 64, -i128::from(value))
}

fn half(value: u32) -> Option<u32> {
    set_aside!();
    value.is_multiple_of(2).then_some(value / 2)
}

fn or_zero(value: Option<u32>) -> u32 {
    set_aside!();
    value.unwrap_or(0)
}

fn named(value: Option<&str>) -> String {
    set_aside!();
    value.map_or_else(|| "nobody".to_owned(), |name| format!("<{name}>"))
}

fn first_letter(text: &str) -> Option<char> {
    set_aside!();
    text.chars().next()
}

fn deeper(value: Option<Option<bool>>) -> Option<Option<bool>> {
    set_aside!();
    match value {
        None => Some(None),
        Some(None) => Some(Some(true)),
        Some(Some(flag)) => (!flag).then_some(Some(false)),
    }
}

fn of_nothing(present: bool) -> Option<()> {
    set_aside!();
    present.then_some(())
}

fn longest(words: Vec<Option<String>>) -> Option<String> {
    set_aside!();
    words.into_iter().flatten().max_by_key(String::len)
}

fn found(numbers: &[u8], wanted: u8) -> Option<(u32, u8)> {
    set_aside!();
    numbers
        .iter()
        .position(|number| *number == wanted)
        .map(|index| (index as u32, wanted))
}

fn parsed(text: &str) -> Result<i32, String> {
    set_aside!();
    text.parse::<i32>()
        .map_err(|error| format!("`{text}`: {error}"))
}

fn checked(value: u8) -> Result<(), u8> {
    set_aside!();
    if value < 100 {
        Ok(())
    } else {
        Err(value - 100)
    }
}

fn both(value: Result<Option<u8>, Option<String>>) -> Result<Option<String>, Option<u8>> {
    set_aside!();
    match value {
        Ok(number) => Err(number),
        Err(text) => Ok(text),
    }
}

fn each(texts: &[String]) -> Vec<Result<u16, String>> {
    set_aside!();
    texts
        .iter()
        .map(|text| text.parse::<u16>().map_err(|_| text.to_uppercase()))
        .collect()
}

fn summed(texts: Vec<String>) -> Result<u32, (u32, String)> {
    set_aside!();
    let mut sum = 0;
    for (index, text) in texts.into_iter().enumerate() {
        sum += text.parse::<u32>().map_err(|_| (index as u32, text))?;
    }
    Ok(sum)
}

/// Translated, and passes on what the island gives it.
fn doubled(text: &str) -> Result<i32, String> {
    Ok(parsed(text)? * 2)
}

fn tuples() {
    println!(
        "{:?} {} {:?} {:?}",
        swapped((7, String::from("seven"))),
        sum_of(&(i32::MIN, i64::MAX, u16::MAX)),
        divided(17, 5),
        nested(((true, '\u{e9}'), (9, (-3, String::from("deep")))))
    );
    println!(
        "{:?} {:?} {:?} {:?} {}",
        eight((1, 2, 3, 4, 5, 6, 7, 8)),
        with_unit(((), 41, ())),
        single((String::from("four"),)),
        rotated([1, 2, 3, 4]),
        total(&[1, 2, 3, 4, u32::MAX - 10])
    );
    println!(
        "{:?} {:?} {:?} {:?}",
        grid([[1, 2], [3, 4], [5, 6]]),
        names(3),
        none(),
        pairs([(1, true), (2, false)])
    );
    println!(
        "{:?} {:?} {:?}",
        [0_u128, u128::from(u64::MAX), u128::MAX, 1 << 127].map(squared),
        [-1_i128, i128::MAX, i128::MIN, -(1 << 64)].map(negated),
        [0, u64::MAX].map(widened)
    );
    let (quotient, remainder) = divided(100, 7);
    println!("{quotient} {remainder}");
}

fn options() {
    println!(
        "{:?} {:?} {} {} {} {} {:?} {:?}",
        half(10),
        half(7),
        or_zero(Some(5)),
        or_zero(None),
        named(Some("ada")),
        named(None),
        first_letter("\u{e9}t\u{e9}"),
        first_letter("")
    );
    println!(
        "{:?} {:?} {:?}",
        [None, Some(None), Some(Some(true)), Some(Some(false))].map(deeper),
        of_nothing(true),
        of_nothing(false)
    );
    println!(
        "{:?} {:?} {:?} {:?}",
        longest(vec![
            Some(String::from("ab")),
            None,
            Some(String::from("abcd"))
        ]),
        longest(vec![None, None]),
        found(&[3, 1, 4, 1, 5], 4),
        found(&[3, 1], 9)
    );
    println!(
        "{:?} {:?} {:?} {:?} {:?}",
        parsed("42"),
        parsed("-7"),
        parsed("4x"),
        checked(99),
        checked(130)
    );
    println!(
        "{:?} {:?} {:?} {:?}",
        both(Ok(Some(1))),
        both(Ok(None)),
        both(Err(Some(String::from("why")))),
        both(Err(None))
    );
    println!(
        "{:?} {:?}",
        each(&[
            String::from("7"),
            String::from("seven"),
            String::from("70000")
        ]),
        summed(vec![
            String::from("1"),
            String::from("two"),
            String::from("3")
        ])
    );
    println!(
        "{:?} {:?} {:?}",
        summed(vec![String::from("1"), String::from("2")]),
        doubled("21"),
        doubled("x")
    );
    if let Some(value) = half(84) {
        println!("matched: {value}");
    }
}

/// A `ControlFlow` each way, of different types when it breaks and when it continues.
fn flowed(flow: ControlFlow<u8, String>) -> ControlFlow<String, u32> {
    set_aside!();
    match flow {
        ControlFlow::Continue(text) => match text.parse::<u32>() {
            Ok(number) => ControlFlow::Continue(number + 1),
            Err(_) => ControlFlow::Break(format!("not a number: {text}")),
        },
        ControlFlow::Break(code) => ControlFlow::Break(format!("broke with {code}")),
    }
}

pub fn main() {
    println!("{:?}", flowed(ControlFlow::Continue(String::from("41"))));
    println!("{:?}", flowed(ControlFlow::Continue(String::from("forty"))));
    println!("{:?}", flowed(ControlFlow::Break(7)));
    tuples();
    options();
}

pub fn panic_case_division_by_zero() {
    divided(1, 0);
}

pub fn panic_case_unwrap_of_none() {
    half(3).unwrap();
}

pub fn panic_case_unwrap_of_err() {
    parsed("nine").unwrap();
}

pub fn panic_case_expect_err() {
    checked(7).expect_err("seven is small enough");
}
