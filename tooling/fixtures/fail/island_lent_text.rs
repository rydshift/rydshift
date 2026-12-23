//@ flags: --islands
//@ backend: swift
// A closure that takes text an island lends it, in a crate that reads the address of text. Swift's
// text lies where its own bytes do, which are a copy of the island's.

fn address(text: &str) -> String {
    format!("{text:p}")
}

fn each<See: FnMut(&str)>(words: &str, mut see: See) {
    let held = 0_u8;
    let pointer = &raw const held;
    // SAFETY: the pointer is to a local that is alive.
    let _ = unsafe { pointer.read() };
    words.split(' ').for_each(|word| see(word));
}

pub fn main() {
    let mut seen = Vec::new();
    each("one two", |word| seen.push(address(word))); //~ ERROR rydshift: a raw pointer, or a trait object, made of a place Swift holds by value and cannot name
    println!("{}", seen.len());
}
