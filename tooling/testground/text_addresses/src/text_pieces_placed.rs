//! Covers: fixtures_text_addresses::text_pieces.
//! The text the standard library cuts out of text, each piece where it lies in the text it was
//! cut from: what its searches, splits and trims give, the text of an optional string, the text
//! `encode_utf8` writes, and text lent to change, as how far into the whole each starts; and a
//! string's buffer, which stays where it is while the string grows within its capacity.

/// How far into `whole` `piece` starts, by their addresses.
fn offset(whole: &str, piece: &str) -> usize {
    piece.as_ptr().addr().wrapping_sub(whole.as_ptr().addr())
}

/// How far into `whole` each piece starts.
fn offsets<'a>(whole: &str, pieces: impl Iterator<Item = &'a str>) -> Vec<usize> {
    pieces.map(|piece| offset(whole, piece)).collect()
}

const GREETING: &str = "hello there";

pub fn main() {
    let owned = String::from("one two\nthree, four\r\nfive");
    let text: &str = &owned;
    println!("lines {:?}", offsets(text, text.lines()));
    println!("split {:?}", offsets(text, text.split(',')));
    println!("whitespace {:?}", offsets(text, text.split_whitespace()));
    println!("ascii {:?}", offsets(text, text.split_ascii_whitespace()));
    println!("rsplit {:?}", offsets(text, text.rsplit(' ')));
    println!("splitn {:?}", offsets(text, text.splitn(2, 'e')));
    println!(
        "terminator {:?}",
        offsets(text, text.split_terminator('\n'))
    );
    println!("inclusive {:?}", offsets(text, text.split_inclusive(' ')));
    println!("matches {:?}", offsets(text, text.matches('o')));
    let indices: Vec<(usize, usize)> = text
        .match_indices('e')
        .map(|(index, piece)| (index, offset(text, piece)))
        .collect();
    println!("indices {indices:?}");
    let mut lines = text.lines();
    let first = lines.next().map(|line| offset(text, line));
    let rest = lines.clone();
    println!("cloned {first:?} {:?} {lines:?}", offsets(text, rest));
    let collected: Vec<&str> = text.split(' ').collect();
    println!(
        "collected {} {:?}",
        collected.len(),
        offsets(text, collected.iter().copied())
    );
    cut(text);
    held();
    lent();
}

/// What splitting and trimming leave of `text`, and of a constant's text.
fn cut(text: &str) {
    let (left, right) = text.split_at(4);
    println!("split_at {} {}", offset(text, left), offset(text, right));
    let checked = text
        .split_at_checked(5)
        .map(|(left, right)| (offset(text, left), offset(text, right)));
    println!(
        "split_at_checked {checked:?} {:?}",
        text.split_at_checked(99)
    );
    let once = text
        .rsplit_once(' ')
        .map(|(left, right)| (offset(text, left), offset(text, right)));
    println!("rsplit_once {once:?}");
    let padded = String::from("  ascii  ");
    println!(
        "ascii trims {} {} {}",
        offset(&padded, padded.trim_ascii()),
        offset(&padded, padded.trim_ascii_start()),
        offset(&padded, padded.trim_ascii_end())
    );
    println!("constant {}", offset(GREETING, GREETING.split_at(6).1));
}

/// The text of an optional string, and the text a character's encoding writes into bytes.
fn held() {
    let named: Option<String> = Some(String::from("named"));
    let same = named.as_deref().is_some_and(|inner| {
        named
            .as_ref()
            .is_some_and(|string| inner.as_ptr() == string.as_ptr())
    });
    println!("as_deref {same}");
    let mut bytes = [0_u8; 8];
    let start = bytes.as_ptr().addr();
    let encoded = 'é'.encode_utf8(&mut bytes[2..]);
    let lies = encoded.as_ptr().addr().wrapping_sub(start);
    println!("encoded {} {lies}", encoded.len());
}

/// Where text lent to change lies.
fn changed(text: &mut str) -> usize {
    text.as_ptr().addr()
}

/// Text lent to change of a string, where it lies in the string's buffer, which the string keeps
/// while it grows within its capacity.
fn lent() {
    let mut owned = String::with_capacity(16);
    owned.push_str("lent text");
    let whole = owned.as_ptr().addr();
    let range = changed(&mut owned[5..]).wrapping_sub(whole);
    let viewed = changed(owned.as_mut_str()).wrapping_sub(whole);
    let part = owned
        .get_mut(1..3)
        .map(|part| changed(part).wrapping_sub(whole));
    owned.push('!');
    let kept = owned.as_ptr().addr() == whole;
    println!("lent {range} {viewed} {part:?} {kept}");
    let shown = format!("{:p}", owned.as_mut_str());
    println!("shown {}", shown == format!("{:p}", owned.as_str()));
}
