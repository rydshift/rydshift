//! A buffer the island gives a program that reads addresses, or lends it inside a value: a vector,
//! a boxed slice, a string and a boxed `str` say where their elements or bytes lie, as they move
//! with them; given outside such a call they say nothing of that.

use std::boxed::Box;
use std::string::String;
use std::vec::Vec;

use crate::wire::lent_where::{addressed, lent};
use crate::wire::{Give, TooLong};

/// `at` as the island writes an address.
fn word(at: usize) -> [u8; 8] {
    u64::try_from(at).unwrap_or(u64::MAX).to_le_bytes()
}

/// What `value` gives inside a call to a program that reads addresses.
fn given_addressed(value: impl Give) -> Result<Vec<u8>, TooLong> {
    let mut written = Vec::new();
    addressed(|| value.give(&mut written))?;
    Ok(written)
}

/// The run header of two `u32`s of the island's own at `at`.
fn run_of_two(at: usize) -> Vec<u8> {
    [
        &(2_u32 | (1 << 31)).to_le_bytes()[..],
        &[3],
        &word(at),
        &4_u64.to_le_bytes(),
        &4_u64.to_le_bytes(),
    ]
    .concat()
}

#[test]
fn a_vector_given_says_where_its_buffer_lies() -> Result<(), TooLong> {
    let mut numbers = Vec::with_capacity(5);
    numbers.extend([7_u32, 8]);
    let at = numbers.as_ptr().addr();
    let written = given_addressed(numbers)?;
    let expected = [
        &run_of_two(at)[..],
        &7_u32.to_le_bytes(),
        &8_u32.to_le_bytes(),
        &5_u64.to_le_bytes(),
        &4_u64.to_le_bytes(),
        &4_u64.to_le_bytes(),
    ]
    .concat();
    assert_eq!(written, expected);
    // Given outside such a call it says only how long it is.
    let mut plain = Vec::new();
    Vec::from([7_u32, 8]).give(&mut plain)?;
    assert_eq!(plain.get(..4), Some(&2_u32.to_le_bytes()[..]));
    Ok(())
}

#[test]
fn a_vector_lent_inside_a_value_says_where_its_buffer_lies() -> Result<(), TooLong> {
    let pair = (Vec::from([1_u32, 2]), 3_u8);
    let mut written = Vec::new();
    lent(&pair, &mut written)?;
    let header = run_of_two(pair.0.as_ptr().addr());
    let found = written.get(24..).and_then(|rest| rest.get(..header.len()));
    assert_eq!(found, Some(&header[..]));
    Ok(())
}

#[test]
fn an_empty_vector_given_lies_where_its_dangling_buffer_does() -> Result<(), TooLong> {
    let empty: Vec<u64> = Vec::new();
    let at = empty.as_ptr().addr();
    let written = given_addressed(empty)?;
    let header = [
        &(1_u32 << 31).to_le_bytes()[..],
        &[3],
        &word(at),
        &8_u64.to_le_bytes(),
        &8_u64.to_le_bytes(),
    ]
    .concat();
    assert_eq!(written.get(..header.len()), Some(&header[..]));
    Ok(())
}

#[test]
fn a_boxed_slice_given_says_where_its_elements_lie() -> Result<(), TooLong> {
    let boxed: Box<[u32]> = Box::from([5_u32, 6]);
    let at = boxed.as_ptr().addr();
    let written = given_addressed(boxed)?;
    let expected = [
        &run_of_two(at)[..],
        &5_u32.to_le_bytes(),
        &6_u32.to_le_bytes(),
    ]
    .concat();
    assert_eq!(written, expected);
    Ok(())
}

#[test]
fn a_string_given_says_where_its_buffer_lies() -> Result<(), TooLong> {
    let mut text = String::with_capacity(6);
    text.push_str("ab");
    let at = text.as_ptr().addr();
    let written = given_addressed(text)?;
    let expected = [
        &[3][..],
        &word(at),
        &2_u32.to_le_bytes(),
        b"ab",
        &6_u64.to_le_bytes(),
    ]
    .concat();
    assert_eq!(written, expected);
    Ok(())
}

#[test]
fn a_boxed_str_given_says_where_its_bytes_lie() -> Result<(), TooLong> {
    let boxed: Box<str> = Box::from("xyz");
    let at = boxed.as_ptr().addr();
    let written = given_addressed(boxed)?;
    let expected = [&[3][..], &word(at), &3_u32.to_le_bytes(), b"xyz"].concat();
    assert_eq!(written, expected);
    Ok(())
}
