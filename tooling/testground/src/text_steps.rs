//! Covers: fixtures::text_iterators.
//! The iterators of text's UTF-16 units and escapes, a `char`'s escapes, what UTF-16 units decode
//! to, a byte slice's ASCII escape and UTF-8 chunks, and the sources made by a function once or
//! again: stepped, written as `Debug` and `Display` write them, and cloned.

use std::char;
use std::iter;

fn utf16() {
    let units: Vec<u16> = "a😀é".encode_utf16().collect();
    println!("{units:?}");
    let mut encoded = "x😀".encode_utf16();
    println!("{:?} {:?}", encoded.next(), encoded.size_hint());
    println!("{encoded:?}");
    let decoded: Vec<Result<char, _>> = char::decode_utf16(units.iter().copied()).collect();
    println!("{decoded:?}");
    let broken = [0x61, 0xD800, 0x62];
    for item in char::decode_utf16(broken) {
        match item {
            Ok(character) => println!("{character}"),
            Err(error) => println!("{} {error} {error:?}", error.unpaired_surrogate()),
        }
    }
    println!(
        "{:?}",
        char::decode_utf16(broken)
            .map(|item| item.unwrap_or(char::REPLACEMENT_CHARACTER))
            .collect::<String>()
    );
}

fn escapes() {
    println!(
        "{} {} {}",
        'a'.escape_default(),
        '\n'.escape_default(),
        'é'.escape_unicode()
    );
    let mut escape = '\t'.escape_default();
    let first = escape.next();
    println!("{first:?} {escape:?} {escape}");
    println!("{:?}", 'é'.escape_debug());
    let text = "tab\tquote\"é😀";
    println!("{}", text.escape_default());
    println!("{}", text.escape_debug());
    println!("{}", text.escape_unicode());
    let mut stepped = text.escape_default();
    println!("{:?} {:?}", stepped.next(), stepped.clone().count());
    println!("{:?}", text.escape_debug().collect::<String>().len());
    let bytes = b"bytes\x00\xff\n";
    println!("{}", bytes.escape_ascii());
    let mut ascii = bytes.escape_ascii();
    let (front, back) = (ascii.next(), ascii.next_back());
    println!("{front:?} {back:?} {ascii}");
    println!("{ascii:?}");
}

fn chunks() {
    let bytes = b"ok\xffstill\xe2\x82";
    for chunk in bytes.utf8_chunks() {
        println!("{:?} {:?}", chunk.valid(), chunk.invalid());
    }
    println!("{:?}", bytes.utf8_chunks());
}

#[expect(
    clippy::clone_on_copy,
    reason = "the fixture clones a `RepeatWith`, whose clone is its copy"
)]
fn made() {
    let mut calls = 0;
    let once: Vec<u32> = iter::once_with(|| {
        calls += 1;
        calls * 10
    })
    .collect();
    println!("{once:?} {calls}");
    let mut next = 1;
    let again: Vec<u32> = iter::repeat_with(|| {
        next *= 2;
        next
    })
    .take(4)
    .collect();
    println!("{again:?}");
    let source = iter::repeat_with(|| 'z');
    println!("{:?}", source.clone().take(2).collect::<String>());
    println!("{:?}", iter::once_with(|| 1).size_hint());
}

pub fn main() {
    utf16();
    escapes();
    chunks();
    made();
}
