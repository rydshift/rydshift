//! Covers: fixtures_text_addresses::text_addresses.
//! The addresses of text: where its first byte lies, the same for text borrowed again of the same
//! string and past it by the bytes before a range, a trim or a split of it, and that of an empty
//! string's.

fn shown(text: &str) -> String {
    format!("{text:p}")
}

/// Where a value of any type lies, as generic code reads it.
fn address<T: ?Sized>(place: &T) -> usize {
    std::ptr::from_ref(place).addr()
}

/// The one of two references that lies first.
fn first<'text, T: ?Sized>(left: &'text T, right: &'text T) -> &'text T {
    if address(right) < address(left) {
        right
    } else {
        left
    }
}

/// Text handed to generic code lies where its first byte does.
fn generic() {
    let owned = String::from("one two three");
    let text = owned.as_str();
    println!(
        "generic {} {} {:?}",
        address(&text[4..]) - address(text),
        address(text) == text.as_ptr().addr(),
        first(&text[8..], &text[4..7])
    );
}

/// How far into `whole` `piece` starts, by their addresses.
fn offset(whole: &str, piece: &str) -> usize {
    piece.as_ptr().addr().wrapping_sub(whole.as_ptr().addr())
}

pub fn main() {
    generic();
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
