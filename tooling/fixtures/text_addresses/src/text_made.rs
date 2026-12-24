//! Text the standard library makes of what is no text, each where it lies: what `str::from_utf8`
//! and `from_utf8_unchecked` make of bytes lies where the bytes do, of a vector, a range of one
//! and an array, and what is cut out of it lies there too, as do each valid run `utf8_chunks`
//! finds and what `String::from_utf8_lossy` borrows; what the `as_str` of `Chars` and of
//! `CharIndices` gives lies in the text the characters go over, past those given from the front,
//! in a clone of them as in them, and `CharIndices::offset` is how far that is. The text `to_str`
//! and `to_string_lossy` give of a path, of operating-system text and of a C string lies where the
//! bytes they view do, and so does that of each part of a path. No address is printed: each is how
//! far past another it lies.

use std::ffi::{CStr, OsStr};
use std::path::Path;

/// How far past `start` the text `piece` starts, by its address.
fn past(start: usize, piece: &str) -> usize {
    piece.as_ptr().addr().wrapping_sub(start)
}

pub fn main() {
    made();
    left();
    lossy();
    viewed();
}

/// Text made of bytes, where the bytes lie.
#[expect(
    invalid_from_utf8,
    reason = "the fixture holds `from_utf8` of bytes that are not UTF-8 refusing them"
)]
fn made() {
    let bytes: Vec<u8> = b"made of bytes".to_vec();
    let start = bytes.as_ptr().addr();
    let whole = std::str::from_utf8(&bytes).map(|text| past(start, text));
    let tail = std::str::from_utf8(&bytes[5..]).map(|text| past(start, text));
    println!("from_utf8 {whole:?} {tail:?}");
    let pieces: Vec<usize> = std::str::from_utf8(&bytes)
        .map(|text| text.split(' ').map(|piece| past(start, piece)).collect())
        .unwrap_or_default();
    println!("pieces {pieces:?}");
    let invalid = std::str::from_utf8(&[0x66, 0xff]).map(|text| text.len());
    println!("invalid {invalid:?}");
    // SAFETY: the bytes from the ninth on are the UTF-8 of "bytes".
    let unchecked = unsafe { std::str::from_utf8_unchecked(&bytes[8..]) };
    println!("unchecked {unchecked} {}", past(start, unchecked));
    let array = *b"an array";
    let at = array.as_ptr().addr();
    if let Ok(text) = std::str::from_utf8(&array) {
        let (left, right) = text.split_at(3);
        println!(
            "array {} {left:?} {} {right:?} {}",
            past(at, text),
            past(at, left),
            past(at, right)
        );
    }
}

/// What characters have left of text, where it lies in the text.
fn left() {
    let owned = String::from("añb€c");
    let text: &str = &owned;
    let start = text.as_ptr().addr();
    let mut characters = text.chars();
    let whole = past(start, characters.as_str());
    characters.next();
    characters.next();
    let front = past(start, characters.as_str());
    characters.next_back();
    let back = characters.as_str();
    let cloned = characters.clone();
    characters.next();
    println!(
        "as_str {whole} {front} {back} {} {} {} {}",
        past(start, back),
        past(start, cloned.as_str()),
        past(start, characters.as_str()),
        characters.as_str()
    );
    let bytes = b"xyz".to_vec();
    let lies = bytes.as_ptr().addr();
    let rest = std::str::from_utf8(&bytes).map(|text| {
        let mut characters = text.chars();
        characters.next();
        past(lies, characters.as_str())
    });
    println!("made chars {rest:?}");
    indexed(text, start);
}

/// What `CharIndices` has left of text and where its next character starts, where the text lies.
fn indexed(text: &str, start: usize) {
    let mut indices = text.char_indices();
    let whole = (indices.offset(), past(start, indices.as_str()));
    let first = indices.next();
    let second = indices.next();
    let front = (
        indices.offset(),
        past(start, indices.as_str()),
        indices.as_str(),
    );
    let last = indices.next_back();
    let cloned = indices.clone();
    let back = (
        indices.offset(),
        past(start, indices.as_str()),
        indices.as_str(),
    );
    while indices.next().is_some() {}
    let ended = (indices.offset(), indices.as_str().len());
    println!("char_indices {whole:?} {first:?} {second:?} {front:?} {last:?} {back:?} {ended:?}");
    println!(
        "cloned {} {} {:?}",
        cloned.offset(),
        past(start, cloned.as_str()),
        cloned.as_str()
    );
}

/// The runs of valid UTF-8 that bytes are, and the text `from_utf8_lossy` borrows of them, where
/// the bytes lie.
fn lossy() {
    let bytes: Vec<u8> = vec![b'a', b'b', 0xff, b'c', 0xe2, 0x82, b'd'];
    let start = bytes.as_ptr().addr();
    let chunks: Vec<(usize, &str, &[u8])> = bytes
        .utf8_chunks()
        .map(|chunk| (past(start, chunk.valid()), chunk.valid(), chunk.invalid()))
        .collect();
    println!("utf8_chunks {chunks:?}");
    let valid = b"valid".to_vec();
    let lies = valid.as_ptr().addr();
    match String::from_utf8_lossy(&valid) {
        std::borrow::Cow::Borrowed(text) => println!("borrowed {text} {}", past(lies, text)),
        std::borrow::Cow::Owned(text) => println!("owned {text}"),
    }
    let replaced = String::from_utf8_lossy(&bytes);
    println!(
        "replaced {replaced:?} {}",
        matches!(replaced, std::borrow::Cow::Owned(_))
    );
}

/// The text a path, operating-system text and a C string give of the bytes they view, where those
/// bytes lie: in the text a path views, in a string a path views, and in the bytes a C string is.
fn viewed() {
    let owned = String::from("dir/stem.tar.gz");
    let text: &str = &owned;
    let start = text.as_ptr().addr();
    let path = Path::new(text);
    let whole = path.to_str().map(|viewed| past(start, viewed));
    let name = path
        .file_name()
        .and_then(|name| name.to_str())
        .map(|viewed| past(start, viewed));
    let stem = path
        .file_stem()
        .and_then(|stem| stem.to_str())
        .map(|viewed| past(start, viewed));
    let extension = path
        .extension()
        .and_then(|extension| extension.to_str())
        .map(|viewed| past(start, viewed));
    let parent = path
        .parent()
        .and_then(|parent| parent.to_str())
        .map(|viewed| past(start, viewed));
    println!("path {whole:?} {name:?} {stem:?} {extension:?} {parent:?}");
    let components: Vec<usize> = path
        .components()
        .filter_map(|component| component.as_os_str().to_str())
        .map(|viewed| past(start, viewed))
        .collect();
    let of_string = Path::new(&owned)
        .file_name()
        .and_then(|name| name.to_str())
        .map(|viewed| past(start, viewed));
    println!("components {components:?} {of_string:?}");
    let os_text = OsStr::new(text);
    let lossy = os_text.to_string_lossy();
    let os_whole = os_text.to_str().map(|viewed| past(start, viewed));
    println!("os_str {os_whole:?} {} {lossy}", past(start, &lossy));
    let bytes: Vec<u8> = b"c text\0".to_vec();
    let lies = bytes.as_ptr().addr();
    let c_text = CStr::from_bytes_with_nul(&bytes).map(|c_str| {
        c_str
            .to_str()
            .map(|viewed| (past(lies, viewed), viewed.len()))
    });
    println!("c_str {c_text:?}");
}
