//! Covers: fixtures_text_addresses::text_addresses.
//! The addresses of text: where its first byte lies, the same for text borrowed again of the same
//! string and past it by the bytes before a range, a trim or a split of it, and that of an empty
//! string's.

fn shown(text: &str) -> String {
    format!("{text:p}")
}

/// How far into `whole` `piece` starts, by their addresses.
fn offset(whole: &str, piece: &str) -> usize {
    piece.as_ptr().addr().wrapping_sub(whole.as_ptr().addr())
}

pub fn main() {
    let owned = String::from("  naïve text");
    let text: &str = &owned;
    let tail = &text[1..];
    println!(
        "text {} {} {}",
        shown(text) == shown(owned.as_str()),
        shown(text) == shown(tail),
        shown(tail) == shown(&owned[1..])
    );
    let trimmed = text.trim_start();
    let split = text
        .split_once(' ')
        .map_or(0, |(_, rest)| offset(text, rest));
    println!("pieces {} {split}", offset(text, trimmed));
    println!("empty {}", shown(String::new().as_str()));
}
