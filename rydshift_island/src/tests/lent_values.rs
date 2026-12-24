//! Where a reference a call gives back refers among the values it was lent behind shared
//! references: after its answer, where in the answer each such reference's value is and where in
//! the arguments the one it refers to was read.

use std::{vec, vec::Vec};

use super::lend::lent;
use crate::wire::lend::Held;
use crate::wire::lent_values::{Frame, answering, write_given};
use crate::wire::{Encode, Fault};

/// The words of `numbers`, each a `u32` as the island writes it.
fn words(numbers: &[u32]) -> Vec<u8> {
    numbers
        .iter()
        .flat_map(|number| number.to_le_bytes())
        .collect()
}

#[test]
fn a_reference_to_what_the_call_lent_says_where_that_was_read() -> Result<(), Fault> {
    // A byte, then two numbers lent behind references, read at 1 and at 3.
    let arguments = [9_u8, 7, 0, 8, 0];
    let _frame = Frame::enter(&arguments);
    let held = Held::new();
    let (_, first, second): (u8, &u16, &u16) = lent(&arguments, &held)?;
    let mut output = Vec::new();
    answering(&mut output, |answer| {
        Encode::encode(&Some(second), answer)?;
        // What the call did not lend is no reference to what it lent.
        Encode::encode(&&5_u16, answer)?;
        Encode::encode(&first, answer)
    })?;
    write_given(&mut output, 0)?;
    let answer = [&[1_u8, 8, 0, 5, 0, 7, 0][..], &words(&[1, 3, 5, 1, 2])].concat();
    assert_eq!(output, answer);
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
    assert_eq!(
        output,
        [&[1_u8, 2, 3, 4, 0][..], &words(&[3, 0, 1])].concat()
    );
    Ok(())
}

#[test]
fn nothing_is_noted_outside_the_answer_or_of_another_type() -> Result<(), Fault> {
    let arguments = [6_u8, 0];
    let _frame = Frame::enter(&arguments);
    let held = Held::new();
    let numbers: &[u16; 1] = lent(&arguments, &held)?;
    let mut output = Vec::new();
    // Written before the answer, as what the call changed is.
    Encode::encode(&numbers, &mut output)?;
    answering(&mut output, |answer| {
        // The number lies where the array does, but is not what was lent.
        if let Some(number) = numbers.first() {
            Encode::encode(&number, answer)?;
        }
        // Nor is what is written to a buffer of its own.
        let mut apart = Vec::new();
        Encode::encode(&numbers, &mut apart)?;
        Encode::encode(&numbers, answer)
    })?;
    write_given(&mut output, 0)?;
    assert_eq!(
        output,
        [&[6_u8, 0, 6, 0, 6, 0][..], &words(&[4, 0, 1])].concat()
    );
    Ok(())
}

#[test]
fn what_is_lent_outside_a_frame_is_noted_by_none() -> Result<(), Fault> {
    let arguments = [3_u8, 0];
    let held = Held::new();
    let lent_number: &u16 = lent(&arguments, &held)?;
    let other = [0_u8];
    let _frame = Frame::enter(&other);
    let mut output = Vec::new();
    answering(&mut output, |answer| Encode::encode(&lent_number, answer))?;
    write_given(&mut output, 0)?;
    assert_eq!(output, [&[3_u8, 0][..], &words(&[0])].concat());
    Ok(())
}
