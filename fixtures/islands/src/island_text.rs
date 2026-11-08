//! Text across an island's boundary: owned and borrowed, in and out. A string is UTF-16 in
//! the program and UTF-8 in the island, and is the same text in both.

/// Reads through a raw pointer, which sets the function around it aside.
macro_rules! set_aside {
    () => {
        let value = 0_u8;
        let pointer = &value as *const u8;
        let _ = unsafe { pointer.read() };
    };
}

fn shout(text: String) -> String {
    set_aside!();
    text.to_uppercase()
}

fn length(text: &str) -> u32 {
    set_aside!();
    text.len() as u32
}

fn letters(text: &str) -> u32 {
    set_aside!();
    text.chars().count() as u32
}

fn reversed(text: &str) -> String {
    set_aside!();
    text.chars().rev().collect()
}

fn first_word(text: &str) -> &str {
    set_aside!();
    text.split(' ').next().unwrap_or("")
}

fn owned_borrow(text: &String) -> u32 {
    set_aside!();
    text.capacity().min(text.len()) as u32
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

fn bytes_of(text: &str) -> String {
    set_aside!();
    text.bytes()
        .map(|byte| format!("{byte:02x}"))
        .collect::<Vec<String>>()
        .join(" ")
}

fn longer<'text>(left: &'text str, right: &'text str) -> &'text str {
    set_aside!();
    if right.len() > left.len() {
        right
    } else {
        left
    }
}

fn halves(text: &str) -> (&str, &str) {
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

fn measured(pair: (&str, &[u8]), extra: Option<&String>, count: Option<&u32>) -> (u32, u32, u32) {
    set_aside!();
    (
        (pair.0.len() + pair.1.len()) as u32,
        extra.map_or(0, |text| text.len() as u32),
        count.copied().unwrap_or(0),
    )
}

fn said(text: &str) {
    set_aside!();
    println!("the island was told: {text}");
}

pub fn main() {
    let samples = [
        "",
        "plain",
        "two words",
        "caf\u{e9}",
        "\u{1F600} grin",
        "nul\0inside",
        "\u{feff}marked",
        "line\nbreak\ttab",
        "\u{10FFFF}\u{E000}\u{D7FF}",
        "\u{65}\u{301} combining",
    ];
    for text in samples {
        println!(
            "{:?}: length {} letters {} first {:?} reversed {:?} bytes {}",
            text,
            length(text),
            letters(text),
            first_word(text),
            reversed(text),
            bytes_of(text)
        );
    }
    println!("shout: {}", shout(String::from("stra\u{df}e")));
    println!("owned borrow: {}", owned_borrow(&String::from("held")));
    println!(
        "joined: {}",
        joined("left", '\u{2192}', String::from("right"))
    );
    println!("repeated: {:?} {:?}", repeated("ab", 3), repeated("ab", 0));
    println!("long: {}", length(&repeated("\u{1F600}x", 40_000)));
    println!(
        "has: {} {}",
        has("caf\u{e9}", '\u{e9}'),
        has("cafe", '\u{e9}')
    );
    println!("greeting: {}", greeting());
    println!("constant: {}", constant());
    println!(
        "longer: {:?} {:?}",
        longer("ab", "abc"),
        longer("same", "size")
    );
    println!(
        "halves: {:?} {:?} {:?}",
        halves("abcd"),
        halves("a\u{e9}b"),
        halves("")
    );
    println!(
        "first of: {:?} {:?}",
        first_of(&[String::from("one"), String::from("two")]),
        first_of(&[])
    );
    let extra = String::from("extra");
    println!(
        "measured: {:?} {:?}",
        measured(("ab", &[1, 2, 3]), Some(&extra), Some(&7)),
        measured(("", &[]), None, None)
    );
    said("hello");
    said("");
    let mut built = String::new();
    for index in 0..5 {
        built = joined(&built, '-', index.to_string());
    }
    println!("built: {built}");
}
