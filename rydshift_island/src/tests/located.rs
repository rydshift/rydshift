//! Where a mutable reference a function gives back refers in what it was lent to change.

use std::{boxed::Box, string::String, vec, vec::Vec};

use super::lend::lent;
use super::wire::encoded;
use crate::wire::lend::Held;
use crate::wire::located::located;

/// The bytes of `&mut vec![1, 2, 3]` of `u8`, with room for exactly three.
const NUMBERS: [u8; 31] = [
    3, 0, 0, 0, 1, 2, 3, 3, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0,
];

/// Where, in the bytes the host reads: the parameter, the place, the path, then the run.
fn at(parameter: u32, place: u32, path: &[u32], range: Option<(u64, u64)>) -> Vec<u8> {
    let mut bytes = vec![1];
    bytes.extend(parameter.to_le_bytes());
    bytes.extend(place.to_le_bytes());
    bytes.extend(u32::try_from(path.len()).unwrap_or(u32::MAX).to_le_bytes());
    path.iter()
        .for_each(|step| bytes.extend(step.to_le_bytes()));
    match range {
        Some((start, count)) => {
            bytes.push(1);
            bytes.extend(start.to_le_bytes());
            bytes.extend(count.to_le_bytes());
        }
        None => bytes.push(0),
    }
    bytes
}

#[test]
fn an_element_is_found_by_its_position() {
    let held = Held::new();
    let numbers: &mut Vec<u8> = match lent(&NUMBERS, &held) {
        Ok(numbers) => numbers,
        Err(malformed) => panic!("{malformed}"),
    };
    let Some(second) = numbers.get_mut(1) else {
        panic!("the vector has no second element");
    };
    let location = located(second, &[(0, &held)]);
    assert_eq!(encoded(&location), Ok(at(0, 0, &[1], None)));
}

#[test]
fn a_slice_is_found_by_what_holds_its_elements_and_the_run_of_them() {
    let held = Held::new();
    let numbers: &mut Vec<u8> = match lent(&NUMBERS, &held) {
        Ok(numbers) => numbers,
        Err(malformed) => panic!("{malformed}"),
    };
    let Some(rest) = numbers.get_mut(1..) else {
        panic!("the vector has no rest");
    };
    let location = located(rest, &[(2, &held)]);
    assert_eq!(encoded(&location), Ok(at(2, 0, &[], Some((1, 2)))));
}

#[test]
fn an_empty_slice_refers_to_nothing_and_a_value_not_lent_to_nothing_lent() {
    let held = Held::new();
    let numbers: &mut Vec<u8> = match lent(&NUMBERS, &held) {
        Ok(numbers) => numbers,
        Err(malformed) => panic!("{malformed}"),
    };
    let Some(none) = numbers.get_mut(0..0) else {
        panic!("the vector has no empty run");
    };
    assert_eq!(encoded(&located(none, &[(0, &held)])), Ok(vec![0]));
    let mut elsewhere = 5_u8;
    assert_eq!(
        encoded(&located(&mut elsewhere, &[(0, &held)])),
        Ok(vec![2])
    );
}

#[test]
fn a_field_is_found_by_its_position_and_text_by_its_bytes() {
    let held = Held::new();
    let pair: &mut (u8, String) = match lent(
        &[&[7, 0, 3, 0, 0, 0][..], b"abc", &3_u64.to_le_bytes()].concat(),
        &held,
    ) {
        Ok(pair) => pair,
        Err(malformed) => panic!("{malformed}"),
    };
    let first = located(&mut pair.0, &[(0, &held)]);
    assert_eq!(encoded(&first), Ok(at(0, 0, &[0], None)));
    let Some(tail) = pair.1.get_mut(1..) else {
        panic!("the text has no tail");
    };
    let text = located(tail, &[(0, &held)]);
    assert_eq!(encoded(&text), Ok(at(0, 0, &[1], Some((1, 2)))));
}

#[test]
fn a_box_is_no_part_of_its_own() {
    let held = Held::new();
    let boxed: &mut Box<u8> = match lent(&[9], &held) {
        Ok(boxed) => boxed,
        Err(malformed) => panic!("{malformed}"),
    };
    let inside: &mut u8 = boxed;
    assert_eq!(
        encoded(&located(inside, &[(0, &held)])),
        Ok(at(0, 0, &[], None))
    );
}

#[test]
fn an_element_of_a_lent_slice_is_found_by_its_position() {
    let held = Held::new();
    let numbers: &mut [u8] = match lent(&[3, 0, 0, 0, 1, 2, 3], &held) {
        Ok(numbers) => numbers,
        Err(malformed) => panic!("{malformed}"),
    };
    let Some(last) = numbers.last_mut() else {
        panic!("the slice has no last element");
    };
    let location = located(last, &[(0, &held)]);
    assert_eq!(encoded(&location), Ok(at(0, 0, &[2], None)));
}

#[test]
fn a_run_of_lent_text_is_found_by_its_bytes() {
    let held = Held::new();
    let text: &mut str = match lent(&[&[0, 4, 0, 0, 0][..], b"tide"].concat(), &held) {
        Ok(text) => text,
        Err(malformed) => panic!("{malformed}"),
    };
    let Some(tail) = text.get_mut(2..) else {
        panic!("the text has no tail");
    };
    let location = located(tail, &[(1, &held)]);
    assert_eq!(encoded(&location), Ok(at(1, 0, &[], Some((2, 2)))));
}
