//! The addresses of text: where its first byte lies, the same for text borrowed again of the same
//! string, past it by the bytes before a range of it, and that of an empty string's. No address is
//! printed but the empty string's.

fn shown(text: &str) -> String {
    format!("{text:p}")
}

pub fn main() {
    let owned = String::from("naïve");
    let text: &str = &owned;
    let tail = &text[1..];
    println!(
        "text {} {} {}",
        shown(text) == shown(owned.as_str()),
        shown(text) == shown(tail),
        shown(tail) == shown(&owned[1..])
    );
    println!("empty {}", shown(String::new().as_str()));
}
