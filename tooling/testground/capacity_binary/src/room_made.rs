//! Covers: fixtures_capacity_binary::roomy.
//! Strings made with room to spare, read here only for their text.

/// A string with room for forty bytes, holding two.
pub fn roomy() -> String {
    let mut text = String::with_capacity(40);
    text.push_str("ab");
    text
}

/// A string grown one push at a time.
pub fn grown(count: usize) -> String {
    let mut text = String::new();
    for _ in 0..count {
        text.push('x');
    }
    text
}

pub fn main() {
    println!("{} {}", roomy(), grown(9));
}
