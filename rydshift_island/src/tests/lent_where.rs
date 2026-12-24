//! What the island lends a method of a program that reads addresses: where it lies, and where each
//! text and run of the island's own inside it lies; one written outside such a loan says nothing of
//! that.

use std::string::String;
use std::vec::Vec;

use super::wire::encoded;
use crate::wire::TooLong;
use crate::wire::lent_where::{addressed, lent};

/// The address of `text` as the island writes it.
fn address_of(text: &str) -> [u8; 8] {
    u64::try_from(text.as_ptr().addr())
        .unwrap_or(u64::MAX)
        .to_le_bytes()
}

#[test]
fn own_text_lent_says_where_it_lies() -> Result<(), TooLong> {
    let owned = String::from("one two");
    let text = owned.as_str();
    let written = addressed(|| encoded(text))?;
    let expected = [
        &[3][..],
        &address_of(text),
        &7_u32.to_le_bytes(),
        b"one two",
    ]
    .concat();
    assert_eq!(written, expected);
    // Outside a loan it is text in no copy, and no more.
    assert_eq!(encoded(text)?.first(), Some(&0));
    Ok(())
}

#[test]
fn text_inside_what_is_lent_says_where_it_lies() -> Result<(), TooLong> {
    let owned = String::from("ab");
    let pair: (&str, u8) = (owned.get(1..).unwrap_or_default(), 9);
    let mut written = Vec::new();
    lent(&pair, &mut written)?;
    let pair_at = u64::try_from(std::ptr::from_ref(&pair).addr()).unwrap_or(u64::MAX);
    assert_eq!(written.get(..8), Some(&pair_at.to_le_bytes()[..]));
    let text = [
        &[3][..],
        &address_of(pair.0),
        &1_u32.to_le_bytes(),
        b"b",
        &[9_u8],
    ]
    .concat();
    assert_eq!(written.get(24..), Some(&text[..]));
    // The loan ended with the write.
    assert_eq!(encoded(pair.0)?.first(), Some(&0));
    Ok(())
}

#[test]
fn an_empty_piece_lies_where_it_starts() -> Result<(), TooLong> {
    let owned = String::from("a  b");
    let pieces: Vec<&str> = owned.split(' ').collect();
    let mut written = Vec::new();
    lent(pieces.as_slice(), &mut written)?;
    let empty = pieces.get(1).copied().unwrap_or("x");
    assert!(empty.is_empty());
    assert_eq!(
        address_of(empty),
        address_of(owned.get(2..).unwrap_or_default())
    );
    let wanted = [&[3][..], &address_of(empty), &0_u32.to_le_bytes()].concat();
    assert!(written.windows(wanted.len()).any(|part| part == wanted));
    Ok(())
}

#[test]
fn a_run_inside_what_is_lent_says_where_it_lies() -> Result<(), TooLong> {
    let numbers = [4_u32, 5, 6];
    let pair: (&[u32], u8) = (numbers.get(1..).unwrap_or_default(), 2);
    let mut written = Vec::new();
    lent(&pair, &mut written)?;
    let run_at = u64::try_from(pair.0.as_ptr().addr()).unwrap_or(u64::MAX);
    let run = [
        &(2_u32 | (1 << 31)).to_le_bytes()[..],
        &[3],
        &run_at.to_le_bytes(),
        &4_u64.to_le_bytes(),
        &4_u64.to_le_bytes(),
        &5_u32.to_le_bytes(),
        &6_u32.to_le_bytes(),
        &[2_u8],
    ]
    .concat();
    assert_eq!(written.get(24..), Some(&run[..]));
    // Outside a loan a run says only how long it is.
    assert_eq!(encoded(pair.0)?.get(..4), Some(&2_u32.to_le_bytes()[..]));
    Ok(())
}

#[test]
fn an_empty_run_lent_lies_where_it_starts() -> Result<(), TooLong> {
    let numbers = [1_u16, 2];
    let empty: &[u16] = numbers.get(2..).unwrap_or_default();
    let written = addressed(|| encoded(empty))?;
    let at = u64::try_from(empty.as_ptr().addr()).unwrap_or(u64::MAX);
    let expected = [
        &(1_u32 << 31).to_le_bytes()[..],
        &[3],
        &at.to_le_bytes(),
        &2_u64.to_le_bytes(),
        &2_u64.to_le_bytes(),
    ]
    .concat();
    assert_eq!(written, expected);
    Ok(())
}
