//! Options, results and `ControlFlow`s across an island's boundary, whatever they hold and
//! however deep.

use std::ops::ControlFlow;

/// Reads through a raw pointer, which sets the function around it aside.
macro_rules! set_aside {
    () => {
        let value = 0_u8;
        let pointer = &value as *const u8;
        let _ = unsafe { pointer.read() };
    };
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

fn total(texts: Vec<String>) -> Result<u32, (u32, String)> {
    set_aside!();
    let mut sum = 0;
    for (index, text) in texts.into_iter().enumerate() {
        sum += text.parse::<u32>().map_err(|_| (index as u32, text))?;
    }
    Ok(sum)
}

/// Translated, and passes on what the island gives it.
fn doubled(text: &str) -> Result<i32, String> {
    let value = parsed(text)?;
    Ok(value * 2)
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
    println!("half: {:?} {:?}", half(10), half(7));
    println!("or zero: {} {}", or_zero(Some(5)), or_zero(None));
    println!("named: {} {}", named(Some("ada")), named(None));
    println!(
        "first letter: {:?} {:?}",
        first_letter("\u{e9}t\u{e9}"),
        first_letter("")
    );
    for value in [None, Some(None), Some(Some(true)), Some(Some(false))] {
        println!("deeper {:?}: {:?}", value, deeper(value));
    }
    println!("of nothing: {:?} {:?}", of_nothing(true), of_nothing(false));
    println!(
        "longest: {:?} {:?}",
        longest(vec![
            Some(String::from("ab")),
            None,
            Some(String::from("abcd"))
        ]),
        longest(vec![None, None])
    );
    println!(
        "found: {:?} {:?}",
        found(&[3, 1, 4, 1, 5], 4),
        found(&[3, 1], 9)
    );
    println!(
        "parsed: {:?} {:?} {:?}",
        parsed("42"),
        parsed("-7"),
        parsed("4x")
    );
    println!("checked: {:?} {:?}", checked(99), checked(130));
    println!(
        "both: {:?} {:?} {:?} {:?}",
        both(Ok(Some(1))),
        both(Ok(None)),
        both(Err(Some(String::from("why")))),
        both(Err(None))
    );
    println!(
        "each: {:?}",
        each(&[
            String::from("7"),
            String::from("seven"),
            String::from("70000")
        ])
    );
    println!(
        "total: {:?} {:?}",
        total(vec![String::from("1"), String::from("2")]),
        total(vec![
            String::from("1"),
            String::from("two"),
            String::from("3")
        ])
    );
    println!("doubled: {:?} {:?}", doubled("21"), doubled("x"));
    if let Some(value) = half(84) {
        println!("matched: {value}");
    }
    match parsed("oops") {
        Ok(value) => println!("unexpected {value}"),
        Err(message) => println!("refused: {message}"),
    }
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
