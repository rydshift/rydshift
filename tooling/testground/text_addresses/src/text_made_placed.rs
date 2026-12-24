//! Covers: fixtures_text_addresses::text_made.
//! Text made of what is no text, each where it lies: what `from_utf8`, `from_utf8_unchecked`,
//! `utf8_chunks` and `from_utf8_lossy` make of bytes where the bytes do, and what the `as_str` of
//! `Chars` and `CharIndices` gives in the text the characters go over, past those given from the
//! front, in a clone of them as in them; and the text `to_str` gives of a path, its name and its
//! components, of operating-system text and of a C string, where the bytes they view lie.

/// How far past `start` the text `piece` starts, by its address.
fn past(start: usize, piece: &str) -> usize {
    piece.as_ptr().addr().wrapping_sub(start)
}

pub fn main() {
    let bytes: Vec<u8> = b"made of bytes".to_vec();
    let start = bytes.as_ptr().addr();
    let tail = std::str::from_utf8(&bytes[5..]).map(|text| past(start, text));
    let pieces: Vec<usize> = std::str::from_utf8(&bytes)
        .map(|text| text.split(' ').map(|piece| past(start, piece)).collect())
        .unwrap_or_default();
    println!("from_utf8 {tail:?} {pieces:?}");
    // SAFETY: the bytes from the ninth on are the UTF-8 of "bytes".
    let unchecked = unsafe { std::str::from_utf8_unchecked(&bytes[8..]) };
    println!("unchecked {unchecked} {}", past(start, unchecked));
    let array = *b"an array";
    let at = array.as_ptr().addr();
    if let Ok(text) = std::str::from_utf8(&array) {
        println!("array {} {}", past(at, text), past(at, text.split_at(3).1));
    }
    let owned = String::from("añb€c");
    let text: &str = &owned;
    let begins = text.as_ptr().addr();
    let mut characters = text.chars();
    characters.next();
    characters.next();
    characters.next_back();
    let cloned = characters.clone();
    characters.next();
    println!(
        "as_str {} {} {}",
        past(begins, cloned.as_str()),
        past(begins, characters.as_str()),
        characters.as_str()
    );
    let mut indices = text.char_indices();
    indices.next();
    indices.next_back();
    let kept = indices.clone();
    indices.next();
    println!(
        "char_indices {} {} {} {:?}",
        kept.offset(),
        past(begins, kept.as_str()),
        indices.offset(),
        indices.as_str()
    );
    let mixed: Vec<u8> = vec![b'a', 0xff, b'b'];
    let lies = mixed.as_ptr().addr();
    let runs: Vec<usize> = mixed
        .utf8_chunks()
        .map(|chunk| past(lies, chunk.valid()))
        .collect();
    let lossy = String::from_utf8_lossy(&bytes);
    println!("chunks {runs:?} {}", past(start, &lossy));
    let path = std::path::Path::new(text);
    let name = path
        .file_name()
        .and_then(|name| name.to_str())
        .map(|viewed| past(begins, viewed));
    let components: Vec<usize> = path
        .components()
        .filter_map(|component| component.as_os_str().to_str())
        .map(|viewed| past(begins, viewed))
        .collect();
    let os_text = std::ffi::OsStr::new(text)
        .to_str()
        .map(|viewed| past(begins, viewed));
    let ended: Vec<u8> = b"c\0".to_vec();
    let ended_at = ended.as_ptr().addr();
    let c_text = std::ffi::CStr::from_bytes_with_nul(&ended)
        .map(|c_str| c_str.to_str().map(|viewed| past(ended_at, viewed)));
    println!(
        "views {:?} {name:?} {components:?} {os_text:?} {c_text:?}",
        path.to_str().map(|viewed| past(begins, viewed))
    );
}
