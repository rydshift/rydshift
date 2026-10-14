//! What an export stands on, run natively.

use std::cell::Cell;
use std::hint::black_box;
use std::panic;
use std::str::Utf8Error;

use crate::support::{
    __rydshift_input, __rydshift_message, __rydshift_message_length, __rydshift_outcome,
    __rydshift_output, __rydshift_output_length, FAILED, PANICKED, RETURNED, answered, guarded,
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
fn outcome() -> (u32, Result<String, Utf8Error>) {
    let pointer = __rydshift_message();
    if pointer.is_null() {
        return (__rydshift_outcome(), Ok(String::new()));
    }
    // SAFETY: the island says its message is this many bytes at `pointer` and keeps them
    // there until the next call into it, and none is made before they are copied.
    let bytes = unsafe { std::slice::from_raw_parts(pointer, __rydshift_message_length()) };
    (
        __rydshift_outcome(),
        std::str::from_utf8(bytes).map(str::to_owned),
    )
}

fn panicked(message: &str) -> (u32, Result<String, Utf8Error>) {
    (PANICKED, Ok(message.to_owned()))
}

#[test]
fn a_call_that_returns_gives_its_value_and_no_message() {
    assert_eq!(guarded(|| 40 + black_box(2)), 42);
    assert_eq!(outcome(), (RETURNED, Ok(String::new())));
    assert_eq!(__rydshift_message_length(), 0);
}

#[test]
fn a_panic_is_caught_with_its_message_and_the_value_means_nothing() {
    assert_eq!(guarded(|| 100 / black_box(0)), 0);
    assert_eq!(outcome(), panicked("attempt to divide by zero"));
}

#[test]
fn a_formatted_message_is_kept_whole() {
    guarded(|| assert!(black_box(false), "width {} of {}", 7, "a row"));
    assert_eq!(outcome(), panicked("width 7 of a row"));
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
    assert_eq!(outcome().0, PANICKED);
    assert_eq!(guarded(|| black_box(5)), 5);
    assert_eq!(outcome(), (RETURNED, Ok(String::new())));
    guarded(|| 100 / black_box(0));
    guarded(|| assert!(black_box(false), "the second"));
    assert_eq!(outcome(), panicked("the second"));
}

#[test]
fn a_panic_the_island_catches_itself_is_not_the_call_panicking() {
    let caught = guarded(|| {
        let inner = panic::catch_unwind(|| 100 / black_box(0));
        i32::from(inner.is_err())
    });
    assert_eq!(caught, 1);
    assert_eq!(outcome(), (RETURNED, Ok(String::new())));
}

#[test]
fn the_panic_that_ends_a_call_is_reported_and_not_one_caught_before_it() {
    guarded(|| -> u8 {
        let caught = panic::catch_unwind(|| 100 / black_box(0));
        assert!(caught.is_err());
        panic::resume_unwind(Box::new("the second"))
    });
    assert_eq!(outcome(), panicked("the second"));
}

#[test]
fn a_panic_raised_past_the_hook_is_reported_by_its_payload() {
    guarded(|| -> u8 { panic::resume_unwind(Box::new("resumed")) });
    assert_eq!(outcome(), panicked("resumed"));
    guarded(|| -> u8 { panic::resume_unwind(Box::new(String::from("resumed, owned"))) });
    assert_eq!(outcome(), panicked("resumed, owned"));
    guarded(|| -> u8 { panic::resume_unwind(Box::new(7_u8)) });
    assert_eq!(outcome(), panicked("Box<dyn Any>"));
}

#[test]
fn the_three_outcomes_are_told_apart() {
    assert_ne!(RETURNED, PANICKED);
    assert_ne!(PANICKED, FAILED);
    assert_ne!(RETURNED, FAILED);
}

/// Hands the island `bytes` the way the host does: where the island says to write them.
fn hand(bytes: &[u8]) {
    let pointer = __rydshift_input(bytes.len());
    assert!(!pointer.is_null());
    // SAFETY: the island made room for this many bytes at `pointer`, and nothing else reads
    // or writes them before the call that follows.
    unsafe { std::ptr::copy_nonoverlapping(bytes.as_ptr(), pointer, bytes.len()) };
}

/// The bytes of the last answer, read the way the host reads them.
fn answer() -> Vec<u8> {
    let pointer = __rydshift_output();
    // SAFETY: the island says its answer is this many bytes at `pointer` and keeps them
    // there until the next call into it, and none is made before they are copied.
    unsafe { std::slice::from_raw_parts(pointer, __rydshift_output_length()) }.to_vec()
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
    assert_eq!(outcome(), (RETURNED, Ok(String::new())));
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
    assert_eq!(outcome(), (FAILED, Ok("nothing to double".to_owned())));
}

#[test]
fn a_panic_in_a_call_in_bytes_is_the_call_panicking() {
    hand(&[0]);
    answered(|input: &[u8], output: &mut Vec<u8>| -> Result<(), String> {
        let _guard = Guard;
        output.push(100 / input.first().copied().unwrap_or(1));
        Ok(())
    });
    assert_eq!(outcome(), panicked("attempt to divide by zero"));
    // The call after it starts clean.
    hand(&[4]);
    answered(doubled);
    assert_eq!(outcome(), (RETURNED, Ok(String::new())));
    assert_eq!(answer(), [8]);
}
