//! What an export stands on, run natively.

use std::hint::black_box;
use std::panic;
use std::str::Utf8Error;
use std::{borrow::ToOwned, cell::Cell};
use std::{boxed::Box, string::String, thread_local, vec::Vec};

use crate::support::{
    FAILED, PANICKED, RETURNED, answered, caller_site, guarded, input, location_column,
    location_file, location_file_length, location_line, message, message_length, outcome, output,
    output_length, tracked,
};

thread_local! {
    static DROPPED: Cell<u32> = const { Cell::new(0) };
}

/// Counts its own drop, to tell whether a panic unwound through the frame that held it.
struct Guard;

impl Drop for Guard {
    fn drop(&mut self) {
        DROPPED.with(|dropped| dropped.set(dropped.get() + 1));
    }
}

/// How the last call ended and its message, read the way the host reads them.
fn ended() -> (u32, Result<String, Utf8Error>) {
    let pointer = message();
    if pointer.is_null() {
        return (outcome(), Ok(String::new()));
    }
    // SAFETY: the island says its message is this many bytes at `pointer` and keeps them
    // there until the next call into it, and none is made before they are copied.
    let bytes = unsafe { std::slice::from_raw_parts(pointer, message_length()) };
    (outcome(), std::str::from_utf8(bytes).map(str::to_owned))
}

fn panicked(message: &str) -> (u32, Result<String, Utf8Error>) {
    (PANICKED, Ok(message.to_owned()))
}

/// The last panic's file, read the way the host reads it.
fn panic_file() -> Result<String, Utf8Error> {
    let pointer = location_file();
    if pointer.is_null() {
        return Ok(String::new());
    }
    // SAFETY: the island keeps the location through the next call, as it does the message.
    let bytes = unsafe { std::slice::from_raw_parts(pointer, location_file_length()) };
    std::str::from_utf8(bytes).map(str::to_owned)
}

#[test]
fn a_call_that_returns_gives_its_value_and_no_message() {
    assert_eq!(guarded(|| 40 + black_box(2)), 42);
    assert_eq!(ended(), (RETURNED, Ok(String::new())));
    assert_eq!(message_length(), 0);
}

#[test]
fn a_panic_is_caught_with_its_message_and_the_value_means_nothing() {
    assert_eq!(guarded(|| 100 / black_box(0)), 0);
    assert_eq!(ended(), panicked("attempt to divide by zero"));
}

#[test]
fn a_formatted_message_is_kept_whole() {
    guarded(|| assert!(black_box(false), "width {} of {}", 7, "a row"));
    assert_eq!(ended(), panicked("width 7 of a row"));
}

#[test]
fn a_panic_keeps_the_location_the_hook_reports() {
    let expected_line = line!() + 1;
    guarded::<()>(|| panic!("located"));
    assert_eq!(panic_file(), Ok(file!().to_owned()));
    assert_eq!(location_line(), expected_line);
    assert_eq!(location_column(), 22);
}

#[track_caller]
fn checked(value: u32) -> u32 {
    assert!(value < 10, "too large");
    value
}

/// Panics where it is, whoever calls it.
fn own(value: u32) -> u32 {
    assert!(value < 10, "own");
    value
}

#[test]
fn a_panic_at_a_tracked_call_is_located_where_the_host_says_the_program_called() {
    // As an export writes it: the site and the call on one line.
    guarded(|| (tracked(panic::Location::caller()), checked(black_box(12))).1);
    assert_eq!(ended(), panicked("too large"));
    assert_eq!(panic_file(), Ok(String::new()));
    assert_eq!(location_line(), 0);
    let file = b"src/main.rs";
    // SAFETY: the island hands room for this many bytes, which nothing else writes before the
    // site is read.
    unsafe { std::ptr::copy_nonoverlapping(file.as_ptr(), input(file.len()), file.len()) };
    caller_site(7, 13);
    guarded(|| (tracked(panic::Location::caller()), checked(black_box(12))).1);
    assert_eq!(panic_file(), Ok("src/main.rs".to_owned()));
    assert_eq!((location_line(), location_column()), (7, 13));
    // A panic past the tracked call keeps its own location, and the next call has no site.
    let tracked_line = line!() + 1;
    guarded(|| (tracked(panic::Location::caller()), own(black_box(12))).1);
    assert_eq!(panic_file(), Ok(file!().to_owned()));
    assert!(location_line() != 0 && location_line() != tracked_line);
    guarded(|| (tracked(panic::Location::caller()), checked(black_box(12))).1);
    assert_eq!(location_line(), 0);
}

#[test]
fn a_panic_runs_the_destructors_it_unwinds_through() {
    let before = DROPPED.with(Cell::get);
    guarded(|| {
        let _guard = Guard;
        100 / black_box(0)
    });
    assert_eq!(DROPPED.with(Cell::get), before + 1);
}

#[test]
fn the_outcome_is_of_the_last_call_only() {
    guarded(|| 100 / black_box(0));
    assert_eq!(ended().0, PANICKED);
    assert_eq!(guarded(|| black_box(5)), 5);
    assert_eq!(ended(), (RETURNED, Ok(String::new())));
    guarded(|| 100 / black_box(0));
    guarded(|| assert!(black_box(false), "the second"));
    assert_eq!(ended(), panicked("the second"));
}

#[test]
fn a_panic_the_island_catches_itself_is_not_the_call_panicking() {
    let caught = guarded(|| {
        let inner = panic::catch_unwind(|| 100 / black_box(0));
        i32::from(inner.is_err())
    });
    assert_eq!(caught, 1);
    assert_eq!(ended(), (RETURNED, Ok(String::new())));
}

#[test]
fn the_panic_that_ends_a_call_is_reported_and_not_one_caught_before_it() {
    guarded(|| -> u8 {
        let caught = panic::catch_unwind(|| 100 / black_box(0));
        assert!(caught.is_err());
        panic::resume_unwind(Box::new("the second"))
    });
    assert_eq!(ended(), panicked("the second"));
}

#[test]
fn a_panic_raised_past_the_hook_is_reported_by_its_payload() {
    guarded(|| -> u8 { panic::resume_unwind(Box::new("resumed")) });
    assert_eq!(ended(), panicked("resumed"));
    guarded(|| -> u8 { panic::resume_unwind(Box::new(String::from("resumed, owned"))) });
    assert_eq!(ended(), panicked("resumed, owned"));
    guarded(|| -> u8 { panic::resume_unwind(Box::new(7_u8)) });
    assert_eq!(ended(), panicked("Box<dyn Any>"));
}

#[test]
fn the_three_outcomes_are_told_apart() {
    assert_ne!(RETURNED, PANICKED);
    assert_ne!(PANICKED, FAILED);
    assert_ne!(RETURNED, FAILED);
}

/// Hands the island `bytes` the way the host does: where the island says to write them.
fn hand(bytes: &[u8]) {
    let pointer = input(bytes.len());
    assert!(!pointer.is_null());
    // SAFETY: the island made room for this many bytes at `pointer`, and nothing else reads
    // or writes them before the call that follows.
    unsafe { std::ptr::copy_nonoverlapping(bytes.as_ptr(), pointer, bytes.len()) };
}

/// The bytes of the last answer, read the way the host reads them.
fn answer() -> Vec<u8> {
    let pointer = output();
    // SAFETY: the island says its answer is this many bytes at `pointer` and keeps them
    // there until the next call into it, and none is made before they are copied.
    unsafe { std::slice::from_raw_parts(pointer, output_length()) }.to_vec()
}

/// A function of bytes: each one doubled, or a refusal of an empty call.
fn doubled(input: &[u8], output: &mut Vec<u8>) -> Result<(), String> {
    if input.is_empty() {
        return Err("nothing to double".to_owned());
    }
    output.extend(input.iter().map(|byte| byte.wrapping_mul(2)));
    Ok(())
}

#[test]
fn a_call_in_bytes_reads_what_it_was_handed_and_leaves_its_answer() {
    hand(&[1, 2, 3]);
    answered(doubled);
    assert_eq!(ended(), (RETURNED, Ok(String::new())));
    assert_eq!(answer(), [2, 4, 6]);
}

#[test]
fn each_call_in_bytes_has_its_own_arguments_and_its_own_answer() {
    hand(&[1, 2, 3, 4, 5]);
    answered(doubled);
    assert_eq!(answer(), [2, 4, 6, 8, 10]);
    hand(&[9]);
    answered(doubled);
    assert_eq!(answer(), [18]);
    // A call that is handed nothing reads nothing of the call before it.
    hand(&[]);
    answered(|input: &[u8], output: &mut Vec<u8>| -> Result<(), String> {
        output.push(u8::try_from(input.len()).unwrap_or(u8::MAX));
        Ok(())
    });
    assert_eq!(answer(), [0]);
}

#[test]
fn a_call_in_bytes_that_cannot_read_its_arguments_fails_and_does_not_panic() {
    hand(&[]);
    answered(doubled);
    assert_eq!(ended(), (FAILED, Ok("nothing to double".to_owned())));
}

#[test]
fn a_panic_in_a_call_in_bytes_is_the_call_panicking() {
    hand(&[0]);
    answered(|input: &[u8], output: &mut Vec<u8>| -> Result<(), String> {
        let _guard = Guard;
        output.push(100 / input.first().copied().unwrap_or(1));
        Ok(())
    });
    assert_eq!(ended(), panicked("attempt to divide by zero"));
    // The call after it starts clean.
    hand(&[4]);
    answered(doubled);
    assert_eq!(ended(), (RETURNED, Ok(String::new())));
    assert_eq!(answer(), [8]);
}
