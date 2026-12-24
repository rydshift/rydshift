//! Where a reference a call gives back refers: after its answer, where in the answer each such
//! reference's value is, and whether it is to a value the call was lent, by where in the arguments
//! that was read and the path of parts down to it, or to the island's own memory, by its address.

use std::rc::Rc;
use std::{ptr, vec, vec::Vec};

use super::lend::lent;
use crate::wire::lend::Held;
use crate::wire::lent_values::{Frame, answering, write_given};
use crate::wire::{Encode, Fault, TooLong};

/// What the island writes of a reference whose value is `at` bytes into the answer, to what was
/// read at `read_at`, down the parts `path`.
fn to_lent(at: u32, read_at: u32, path: &[u32]) -> Vec<u8> {
    let count = u32::try_from(path.len()).unwrap_or(u32::MAX);
    let mut written = at.to_le_bytes().to_vec();
    written.push(0);
    for number in [read_at, count].iter().chain(path) {
        written.extend(number.to_le_bytes());
    }
    written
}

/// What it writes of one to `value`, which is the island's own.
fn to_own<Value>(at: u32, value: &Value) -> Vec<u8> {
    let address = u64::try_from(ptr::from_ref(value).addr()).unwrap_or(u64::MAX);
    let mut written = at.to_le_bytes().to_vec();
    written.push(1);
    written.extend(address.to_le_bytes());
    written
}

/// What it writes of one into the allocation of `link`, down the parts `path`.
fn to_shared(at: u32, link: u64, path: &[u32]) -> Vec<u8> {
    let count = u32::try_from(path.len()).unwrap_or(u32::MAX);
    let mut written = at.to_le_bytes().to_vec();
    written.push(2);
    written.extend(link.to_le_bytes());
    for number in [count].iter().chain(path) {
        written.extend(number.to_le_bytes());
    }
    written
}

/// `answer`, then `given`, each a reference it gave, then how many bytes those are.
fn answered(answer: &[u8], given: &[Vec<u8>]) -> Vec<u8> {
    let given = given.concat();
    let length = u32::try_from(given.len()).unwrap_or(u32::MAX);
    [answer, &given, &length.to_le_bytes()].concat()
}

/// The answer `body` writes, and where its references refer.
fn answer(body: impl FnOnce(&mut Vec<u8>) -> Result<(), TooLong>) -> Result<Vec<u8>, TooLong> {
    let mut output = Vec::new();
    answering(&mut output, body)?;
    write_given(&mut output, 0)?;
    Ok(output)
}

#[test]
fn a_reference_says_where_what_it_refers_to_was_read_or_lies() -> Result<(), Fault> {
    // A byte, then two numbers lent behind references, read at 1 and at 3.
    let arguments = [9_u8, 7, 0, 8, 0];
    let _frame = Frame::enter(&arguments);
    let held = Held::new();
    let (_, first, second): (u8, &u16, &u16) = lent(&arguments, &held)?;
    let own = 5_u16;
    let output = answer(|answer| {
        Encode::encode(&Some(second), answer)?;
        Encode::encode(&&own, answer)?;
        Encode::encode(&first, answer)
    })?;
    let given = [to_lent(1, 3, &[]), to_own(3, &own), to_lent(5, 1, &[])];
    assert_eq!(output, answered(&[1, 8, 0, 5, 0, 7, 0], &given));
    Ok(())
}

#[test]
fn an_answer_written_apart_says_where_it_lies_once_placed() -> Result<(), Fault> {
    let arguments = [4_u8, 0];
    let _frame = Frame::enter(&arguments);
    let held = Held::new();
    let lent_number: &u16 = lent(&arguments, &held)?;
    let mut written = Vec::new();
    answering(&mut written, |answer| Encode::encode(&lent_number, answer))?;
    // What the call changed went first, and the answer after it.
    let mut output = vec![1_u8, 2, 3];
    let start = output.len();
    output.extend(written);
    write_given(&mut output, start)?;
    assert_eq!(output, answered(&[1, 2, 3, 4, 0], &[to_lent(3, 0, &[])]));
    Ok(())
}

#[test]
fn a_part_of_what_was_lent_is_found_by_its_path() -> Result<(), Fault> {
    // Two pairs of a byte and a number.
    let arguments = [1_u8, 2, 0, 3, 4, 0];
    let _frame = Frame::enter(&arguments);
    let held = Held::new();
    let pairs: &[(u8, u16); 2] = lent(&arguments, &held)?;
    let [_, second] = pairs;
    let output = answer(|answer| {
        Encode::encode(&second, answer)?;
        Encode::encode(&&second.1, answer)?;
        Encode::encode(&pairs, answer)
    })?;
    let given = [
        to_lent(0, 0, &[1]),
        to_lent(3, 0, &[1, 1]),
        to_lent(5, 0, &[]),
    ];
    assert_eq!(output, answered(&[3, 4, 0, 4, 0, 1, 2, 0, 3, 4, 0], &given));
    Ok(())
}

#[test]
fn an_element_of_a_run_that_was_lent_is_found_by_its_index() -> Result<(), Fault> {
    let mut arguments = Vec::new();
    [(1_u8, 2_u16), (3, 4), (5, 6)]
        .as_slice()
        .encode(&mut arguments)?;
    let _frame = Frame::enter(&arguments);
    let held = Held::new();
    let pairs: &[(u8, u16)] = lent(&arguments, &held)?;
    let output = answer(|answer| {
        Encode::encode(&pairs.last(), answer)?;
        Encode::encode(&pairs.first().map(|pair| &pair.0), answer)
    })?;
    let given = [to_lent(1, 0, &[2]), to_lent(5, 0, &[0, 0])];
    assert_eq!(output, answered(&[1, 5, 6, 0, 1, 1], &given));
    Ok(())
}

#[test]
fn nothing_is_noted_outside_the_answer() -> Result<(), Fault> {
    let arguments = [6_u8, 0];
    let _frame = Frame::enter(&arguments);
    let held = Held::new();
    let number: &u16 = lent(&arguments, &held)?;
    let mut output = Vec::new();
    // Written before the answer, as what the call changed is.
    Encode::encode(&number, &mut output)?;
    answering(&mut output, |answer| {
        // Nor is what is written to a buffer of its own.
        let mut apart = Vec::new();
        Encode::encode(&number, &mut apart)?;
        Encode::encode(&number, answer)
    })?;
    write_given(&mut output, 0)?;
    assert_eq!(output, answered(&[6, 0, 6, 0], &[to_lent(2, 0, &[])]));
    Ok(())
}

#[test]
fn what_is_lent_outside_a_frame_lies_where_the_island_has_it() -> Result<(), Fault> {
    let arguments = [3_u8, 0];
    let held = Held::new();
    let lent_number: &u16 = lent(&arguments, &held)?;
    let other = [0_u8];
    let _frame = Frame::enter(&other);
    let output = answer(|answer| Encode::encode(&lent_number, answer))?;
    assert_eq!(output, answered(&[3, 0], &[to_own(0, lent_number)]));
    Ok(())
}

#[test]
fn what_an_allocation_of_the_islands_alone_holds_is_its_own() -> Result<(), Fault> {
    let _frame = Frame::enter(&[]);
    let shared = Rc::new(12_u16);
    let output = answer(|answer| Encode::encode(&&*shared, answer))?;
    assert_eq!(output, answered(&[12, 0], &[to_own(0, &*shared)]));
    Ok(())
}

#[test]
fn a_reference_into_a_shared_allocation_names_its_link() -> Result<(), Fault> {
    // Link 77, lent, with the value, a pair, and one strong reference the program holds besides.
    let mut arguments = 77_u64.to_le_bytes().to_vec();
    arguments.extend([1, 1, 3, 4, 0]);
    arguments.extend(1_u64.to_le_bytes());
    arguments.extend(0_u64.to_le_bytes());
    let _frame = Frame::enter(&arguments);
    let held = Held::new();
    let pair: &Rc<(u8, u16)> = lent(&arguments, &held)?;
    let output = answer(|answer| {
        Encode::encode(&&**pair, answer)?;
        Encode::encode(&&pair.1, answer)
    })?;
    let given = [to_shared(0, 77, &[]), to_shared(3, 77, &[1])];
    assert_eq!(output, answered(&[3, 4, 0, 4, 0], &given));
    Ok(())
}
