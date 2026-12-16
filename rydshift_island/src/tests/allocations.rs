//! Text lent with the allocation it is in: one copy of each allocation, at one address for as
//! long as the run lasts, so text lent again is where it was. Each test names allocations of its
//! own, since the copies are the run's.

use std::vec::Vec;

use super::lend::lent;
use super::wire::{decoded, encoded};
use crate::wire::Malformed;
use crate::wire::lend::Held;

/// `text` as the program lends it, from `allocation` at `offset`.
pub(super) fn placed_text(allocation: u64, offset: u64, text: &str) -> Vec<u8> {
    [
        &[1][..],
        &allocation.to_le_bytes(),
        &offset.to_le_bytes(),
        &plain(text),
    ]
    .concat()
}

/// `text` as the program lends it where it knows no allocation of it.
pub(super) fn unplaced_text(text: &str) -> Vec<u8> {
    [&[0][..], &plain(text)].concat()
}

/// `text`'s length and bytes.
fn plain(text: &str) -> Vec<u8> {
    let length = u32::try_from(text.len()).unwrap_or(u32::MAX);
    [&length.to_le_bytes()[..], text.as_bytes()].concat()
}

#[test]
fn text_lent_again_is_where_it_was() -> Result<(), Malformed> {
    let (first, second, third) = (Held::new(), Held::new(), Held::new());
    let piece: &str = lent(&placed_text(0x5101, 2, "cd"), &first)?;
    let whole: &str = lent(&placed_text(0x5101, 0, "abcd"), &second)?;
    assert_eq!(whole.as_ptr().wrapping_add(2), piece.as_ptr());
    let again: &str = lent(&placed_text(0x5101, 0, "abcd"), &third)?;
    assert_eq!((again, again.as_ptr()), ("abcd", whole.as_ptr()));
    Ok(())
}

#[test]
fn two_allocations_are_two_copies() -> Result<(), Malformed> {
    let held = Held::new();
    let one: &str = lent(&placed_text(0x5201, 0, "same"), &held)?;
    let other: &str = lent(&placed_text(0x5202, 0, "same"), &held)?;
    assert_eq!(one, other);
    assert_ne!(one.as_ptr(), other.as_ptr());
    Ok(())
}

#[test]
fn what_the_allocation_holds_now_is_what_is_read() -> Result<(), Malformed> {
    let (before, after) = (Held::new(), Held::new());
    let first: &str = lent(&placed_text(0x5301, 0, "ab"), &before)?;
    let first = first.as_ptr();
    drop(before);
    let changed: &str = lent(&placed_text(0x5301, 0, "xy"), &after)?;
    assert_eq!((changed, changed.as_ptr()), ("xy", first));
    Ok(())
}

#[test]
fn a_copy_too_short_grows_and_what_borrows_the_old_one_keeps_it() -> Result<(), Malformed> {
    let held = Held::new();
    let short: &str = lent(&placed_text(0x5401, 0, "ab"), &held)?;
    let far: &str = lent(&placed_text(0x5401, 4, "ef"), &held)?;
    assert_eq!(short, "ab");
    assert_eq!(far, "ef");
    let start: &str = lent(&placed_text(0x5401, 0, "ab"), &held)?;
    assert_eq!(start.as_ptr().wrapping_add(4), far.as_ptr());
    Ok(())
}

#[test]
fn text_kept_for_the_run_is_in_the_copy_of_its_allocation() -> Result<(), Malformed> {
    let held = Held::new();
    let lent_text: &str = lent(&placed_text(0x5501, 1, "ow"), &held)?;
    let kept: &'static str = decoded(&placed_text(0x5501, 1, "ow"))?;
    assert_eq!((kept, kept.as_ptr()), ("ow", lent_text.as_ptr()));
    let unplaced: &'static str = decoded(&unplaced_text("ow"))?;
    assert_ne!(unplaced.as_ptr(), kept.as_ptr());
    Ok(())
}

#[test]
fn placed_text_that_is_not_utf8_or_past_the_address_space_is_refused() {
    let mut invalid = placed_text(0x5601, 0, "a");
    if let Some(last) = invalid.last_mut() {
        *last = 0xFF;
    }
    let held = Held::new();
    assert_eq!(lent::<&str>(&invalid, &held), Err(Malformed::Text));
    assert_eq!(
        lent::<&str>(&placed_text(0x5602, u64::MAX, "a"), &held),
        Err(Malformed::Truncated)
    );
}

#[test]
fn text_given_back_from_a_copy_says_where_it_is() -> Result<(), Malformed> {
    let held = Held::new();
    let whole: &str = lent(&placed_text(0x5701, 3, "wxyz"), &held)?;
    let piece = whole.get(1..3).unwrap_or_default();
    assert_eq!(encoded(&piece), Ok(placed_text(0x5701, 4, "xy")));
    assert_eq!(encoded(&"xy"), Ok(unplaced_text("xy")));
    Ok(())
}

#[test]
fn a_byte_before_text_that_is_neither_is_refused() {
    let text = [&[2][..], &plain("a")].concat();
    let held = Held::new();
    assert_eq!(lent::<&str>(&text, &held), Err(Malformed::Variant(2)));
}

#[test]
fn text_borrowed_past_its_call_keeps_its_bytes_where_another_allocation_takes_its_place()
-> Result<(), Malformed> {
    let kept: &'static str = decoded(&placed_text(0x5801, 0, "second"))?;
    // The program let go of what held "second", and the text in that place now is another's.
    let held = Held::new();
    let other: &str = lent(&placed_text(0x5801, 0, "named"), &held)?;
    assert_eq!((kept, other), ("second", "named"));
    assert_ne!(kept.as_ptr(), other.as_ptr());
    // Text from the copy the program no longer has is given back as text of its own.
    assert_eq!(encoded(&kept), Ok(unplaced_text("second")));
    assert_eq!(encoded(&other), Ok(placed_text(0x5801, 0, "named")));
    // What only a call borrowed is written over where it was, once the call is over.
    let other = other.as_ptr();
    drop(held);
    let again = Held::new();
    let changed: &str = lent(&placed_text(0x5801, 0, "nimbus"), &again)?;
    assert_eq!((changed, changed.as_ptr()), ("nimbus", other));
    // Where a run kept past its call is the same, nothing moves.
    let lasting = Held::answered();
    let held_on: &str = lent(&placed_text(0x5901, 0, "tide"), &lasting)?;
    let same: &'static str = decoded(&placed_text(0x5901, 0, "tide"))?;
    assert_eq!(same.as_ptr(), held_on.as_ptr());
    Ok(())
}
