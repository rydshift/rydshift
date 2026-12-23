//! Text lent with the allocation it is in: one copy of each allocation, at one address for as
//! long as the run lasts, so text lent again is where it was. Each test names allocations of its
//! own, since the copies are the run's.

use std::string::String;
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
fn a_byte_before_text_that_says_nothing_of_its_place_is_refused() {
    let text = [&[3][..], &plain("a")].concat();
    let held = Held::new();
    assert_eq!(lent::<&str>(&text, &held), Err(Malformed::Variant(3)));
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

/// `elements` as the program lends a run of them, from the element `first` of `allocation`.
fn placed_run(allocation: u64, first: u64, elements: &[u32]) -> Vec<u8> {
    let length = u32::try_from(elements.len()).unwrap_or(u32::MAX) | (1 << 31);
    let mut written = [
        &length.to_le_bytes()[..],
        &[1],
        &allocation.to_le_bytes(),
        &first.to_le_bytes(),
    ]
    .concat();
    for element in elements {
        written.extend_from_slice(&element.to_le_bytes());
    }
    written
}

/// What follows the elements of a vector of `u32`s with room for `capacity`.
fn vector_layout(capacity: u64) -> Vec<u8> {
    [capacity, 4, 4].map(u64::to_le_bytes).concat()
}

#[test]
fn runs_of_one_allocation_are_as_far_apart_as_in_the_program() -> Result<(), Malformed> {
    let held = Held::new();
    let whole: &[u32] = lent(&placed_run(0x6101, 0, &[1, 2, 3]), &held)?;
    let piece: &[u32] = lent(&placed_run(0x6101, 1, &[2, 3]), &held)?;
    assert_eq!((whole, piece), (&[1, 2, 3][..], &[2, 3][..]));
    assert_eq!(whole.as_ptr().wrapping_add(1), piece.as_ptr());
    let bytes = [&vector_layout(8)[..]].concat();
    let vector: &Vec<u32> = lent(&[placed_run(0x6101, 0, &[1, 2, 3]), bytes].concat(), &held)?;
    assert_eq!((vector.as_slice(), vector.capacity()), (&[1, 2, 3][..], 8));
    Ok(())
}

#[test]
fn a_run_lent_to_change_is_changed_where_it_is_and_given_back() -> Result<(), Malformed> {
    let (before, during) = (Held::new(), Held::new());
    let shared: &[u32] = lent(&placed_run(0x6102, 0, &[1, 2]), &before)?;
    let at = shared.as_ptr();
    drop(before);
    let changed: &mut [u32] = lent(&placed_run(0x6102, 0, &[1, 2]), &during)?;
    assert_eq!(changed.as_ptr(), at);
    changed.reverse();
    let mut output = Vec::new();
    assert_eq!(during.give_back(&mut output), Ok(()));
    assert_eq!(encoded(&[2_u32, 1][..]), Ok(output));
    Ok(())
}

#[test]
fn text_lent_to_change_is_where_it_was_and_goes_back_as_text_of_its_own() -> Result<(), Malformed> {
    let (before, during) = (Held::new(), Held::new());
    let shared: &str = lent(&placed_text(0x5A01, 1, "ab"), &before)?;
    let at = shared.as_ptr();
    drop(before);
    let changed: &mut str = lent(&placed_text(0x5A01, 1, "ab"), &during)?;
    assert_eq!(changed.as_ptr(), at);
    changed.make_ascii_uppercase();
    let mut output = Vec::new();
    assert_eq!(during.give_back(&mut output), Ok(()));
    assert_eq!(output, unplaced_text("AB"));
    Ok(())
}

#[test]
fn a_string_behind_a_reference_is_where_its_text_is() -> Result<(), Malformed> {
    let held = Held::new();
    let bytes = [&placed_text(0x5B01, 0, "owned")[..], &9_u64.to_le_bytes()].concat();
    let string: &String = lent(&bytes, &held)?;
    let piece: &str = lent(&placed_text(0x5B01, 2, "ned"), &held)?;
    assert_eq!((string.as_str(), string.capacity()), ("owned", 9));
    assert_eq!(string.as_ptr().wrapping_add(2), piece.as_ptr());
    Ok(())
}

#[test]
fn a_run_given_back_says_where_it_is() -> Result<(), Malformed> {
    let held = Held::new();
    let whole: &[u32] = lent(&placed_run(0x6001, 2, &[7, 8, 9]), &held)?;
    let piece = whole.get(1..).unwrap_or_default();
    assert_eq!(encoded(piece), Ok(placed_run(0x6001, 3, &[8, 9])));
    let names: &[String] = lent(&placed_strings(0x6002, 4, &["a", "b"]), &held)?;
    let last = names.get(1..).unwrap_or_default();
    assert_eq!(encoded(last), Ok(placed_strings(0x6002, 5, &["b"])));
    Ok(())
}

/// `texts` as the program lends a run of strings, from the element `first` of `allocation`.
fn placed_strings(allocation: u64, first: u64, texts: &[&str]) -> Vec<u8> {
    let length = u32::try_from(texts.len()).unwrap_or(u32::MAX) | (1 << 31);
    let mut written = [
        &length.to_le_bytes()[..],
        &[1],
        &allocation.to_le_bytes(),
        &first.to_le_bytes(),
    ]
    .concat();
    for text in texts {
        written.extend(unplaced_text(text));
        written.extend(u64::try_from(text.len()).unwrap_or(u64::MAX).to_le_bytes());
    }
    written
}

#[test]
fn runs_that_own_what_they_hold_overlap_as_in_the_program() -> Result<(), Malformed> {
    let (first, second) = (Held::new(), Held::new());
    let whole: &[String] = lent(&placed_strings(0x5D01, 0, &["a", "b", "c"]), &first)?;
    let piece: &[String] = lent(&placed_strings(0x5D01, 1, &["b", "c"]), &second)?;
    assert_eq!(whole.as_ptr().wrapping_add(1), piece.as_ptr());
    drop(first);
    assert_eq!(piece, ["b", "c"]);
    drop(second);
    let after = Held::new();
    let again: &[String] = lent(&placed_strings(0x5D01, 0, &["x", "y"]), &after)?;
    assert_eq!(again, ["x", "y"]);
    Ok(())
}

#[test]
fn an_element_a_longer_borrow_still_holds_is_not_read_where_the_program_changed_it()
-> Result<(), Malformed> {
    let (longer, call) = (Held::answered(), Held::new());
    let before: &[String] = lent(&placed_strings(0x5E01, 0, &["old"]), &longer)?;
    let same: &[String] = lent(&placed_strings(0x5E01, 0, &["old"]), &call)?;
    assert_eq!(before.as_ptr(), same.as_ptr());
    drop(call);
    let later = Held::new();
    let changed: &[String] = lent(&placed_strings(0x5E01, 0, &["new"]), &later)?;
    assert_eq!(
        (before, changed),
        (&["old".into()][..], &["new".into()][..])
    );
    Ok(())
}

#[test]
fn a_run_that_owns_what_it_holds_goes_back_as_the_function_left_it() -> Result<(), Malformed> {
    let held = Held::new();
    let changed: &mut [String] = lent(&placed_strings(0x5F01, 0, &["a", "b"]), &held)?;
    changed.swap(0, 1);
    let mut output = Vec::new();
    assert_eq!(held.give_back(&mut output), Ok(()));
    let left: Vec<String> = Vec::from(["b".into(), "a".into()]);
    assert_eq!(encoded(left.as_slice()), Ok(output));
    Ok(())
}

#[test]
fn an_allocation_the_program_let_go_of_is_no_longer_found() -> Result<(), Malformed> {
    let (before, after) = (Held::new(), Held::new());
    let gone: &str = lent(&placed_text(0x5C01, 0, "gone"), &before)?;
    assert_eq!(encoded(&gone), Ok(placed_text(0x5C01, 0, "gone")));
    drop(before);
    let released = [&[2][..], &0x5C01_u64.to_le_bytes(), &unplaced_text("next")].concat();
    let next: &str = lent(&released, &after)?;
    assert_eq!(next, "next");
    let again: &str = lent(&placed_text(0x5C01, 0, "back"), &after)?;
    assert_eq!(encoded(&again), Ok(placed_text(0x5C01, 0, "back")));
    Ok(())
}
