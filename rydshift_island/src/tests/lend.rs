//! How an export lends a function what it read for a parameter that borrows, and lends it to
//! change.

use std::{borrow::ToOwned, mem::ManuallyDrop};
use std::{format, string::String, vec, vec::Vec};

use crate::wire::elements::{HeldElements, LentElements};
use crate::wire::forget::{Copied, Forget};
use crate::wire::lend::{
    Held, Lent, LentFields, LentMut, LentRecord, LentString, LentVec, held_of,
};
use crate::wire::{Decode, Input, Malformed, decode_variant};

use super::wire::{decoded, encoded};

fn letters(text: &str) -> usize {
    text.chars().count()
}

fn total(numbers: &[u16]) -> u32 {
    numbers.iter().map(|number| u32::from(*number)).sum()
}

fn described(named: Option<&str>, pair: (&str, u8), row: &(u8, String)) -> String {
    format!("{named:?} {pair:?} {row:?}")
}

#[test]
fn what_an_export_holds_is_lent_as_the_parameter_the_function_declares() {
    // The export never names the type it holds: it is whatever the parameter borrows.
    let text: Result<LentString, Malformed> = decoded(&[2, 0, 0, 0, 0xC3, 0xA9]);
    assert_eq!(text.and_then(|held| Lent::lend(&held).map(letters)), Ok(1));
    let numbers: Result<LentVec<u16>, Malformed> = decoded(&[2, 0, 0, 0, 1, 0, 2, 1]);
    assert_eq!(
        numbers.and_then(|held| Lent::lend(&held).map(total)),
        Ok(259)
    );
    let named: Result<Option<LentString>, Malformed> = decoded(&[1, 1, 0, 0, 0, b'a']);
    let pair: Result<(LentString, u8), Malformed> = decoded(&[1, 0, 0, 0, b'b', 7]);
    let row: Result<Copied<(u8, String)>, Malformed> =
        decoded(&[9, 1, 0, 0, 0, b'c', 1, 0, 0, 0, 0, 0, 0, 0]);
    let (Ok(named), Ok(pair), Ok(row)) = (&named, &pair, &row) else {
        panic!("the arguments were not read");
    };
    let lent = (|| -> Result<String, Malformed> {
        Ok(described(
            Lent::lend(named)?,
            Lent::lend(pair)?,
            Lent::lend(row)?,
        ))
    })();
    assert_eq!(lent, Ok("Some(\"a\") (\"b\", 7) (9, \"c\")".to_owned()));
}

fn joined(names: &[(&str, u8)]) -> String {
    names
        .iter()
        .map(|(name, count)| format!("{name}{count}"))
        .collect()
}

#[test]
fn a_slice_whose_elements_borrow_is_lent_as_the_elements_lent_one_by_one() {
    let held: Result<HeldElements<(LentString, u8)>, Malformed> =
        decoded(&[2, 0, 0, 0, 1, 0, 0, 0, b'a', 3, 2, 0, 0, 0, 0xC3, 0xA9, 4]);
    let written = held.and_then(|held| {
        let lent = ManuallyDrop::new(LentElements::lend(&held)?);
        let answer = joined(&lent);
        ManuallyDrop::into_inner(lent).forget();
        Ok(answer)
    });
    assert_eq!(written, Ok("a3\u{e9}4".to_owned()));
}

/// A struct that borrows, as a function of the crate takes one.
#[derive(Debug, Clone, Copy)]
struct Rules<'rules> {
    names: &'rules [u16],
    message: Option<&'rules str>,
    limit: u8,
}

/// An enum that borrows.
#[derive(Debug)]
enum Shape<'shape> {
    Empty,
    Named(&'shape str, Rules<'shape>),
}

// What the compiler writes for each, never naming a field's type.
impl<'held> Lent<'held> for Rules<'held> {
    type Held = LentFields<Rules<'static>>;

    fn lend(held: &'held Self::Held) -> Result<Self, Malformed> {
        Ok(Rules {
            names: held.field(0)?,
            message: held.field(1)?,
            limit: held.field(2)?,
        })
    }
}

impl LentRecord for Rules<'static> {
    fn held(input: &mut Input<'_>) -> Result<LentFields<Self>, Malformed> {
        LentFields::new(0)
            .read(input, |record: &Self| {
                let Self { names: field, .. } = record;
                held_of(field)
            })?
            .read(input, |record: &Self| {
                let Self { message: field, .. } = record;
                held_of(field)
            })?
            .read(input, |record: &Self| {
                let Self { limit: field, .. } = record;
                held_of(field)
            })
    }
}

impl<'held> Lent<'held> for Shape<'held> {
    type Held = LentFields<Shape<'static>>;

    fn lend(held: &'held Self::Held) -> Result<Self, Malformed> {
        match held.variant() {
            0 => Ok(Shape::Empty),
            1 => Ok(Shape::Named(held.field(0)?, held.field(1)?)),
            index => Err(Malformed::Variant(index)),
        }
    }
}

impl LentRecord for Shape<'static> {
    fn held(input: &mut Input<'_>) -> Result<LentFields<Self>, Malformed> {
        match decode_variant(input)? {
            0 => Ok(LentFields::new(0)),
            1 => LentFields::new(1)
                .read(input, |record: &Self| {
                    if let Self::Named(field, ..) = record {
                        held_of(field)
                    } else {
                        Held::new()
                    }
                })?
                .read(input, |record: &Self| {
                    if let Self::Named(_, field, ..) = record {
                        held_of(field)
                    } else {
                        Held::new()
                    }
                }),
            index => Err(Malformed::Variant(index)),
        }
    }
}

fn shown(shape: Shape<'_>) -> String {
    format!("{shape:?}")
}

#[test]
fn a_struct_or_an_enum_that_borrows_is_lent_field_by_field() {
    // `Shape::Named("n", Rules { names: &[1, 2], message: Some("m"), limit: 3 })`, as the host
    // writes it: the variant, then each field as what it borrows.
    let held: Result<LentFields<Shape<'static>>, Malformed> = decoded(&[
        1, 0, 0, 0, 1, 0, 0, 0, b'n', 2, 0, 0, 0, 1, 0, 2, 0, 1, 1, 0, 0, 0, b'm', 3,
    ]);
    assert_eq!(
        held.and_then(|held| Lent::lend(&held).map(shown)),
        Ok("Named(\"n\", Rules { names: [1, 2], message: Some(\"m\"), limit: 3 })".to_owned())
    );
    let empty: Result<LentFields<Shape<'static>>, Malformed> = decoded(&[0, 0, 0, 0]);
    assert_eq!(
        empty.and_then(|held| Lent::lend(&held).map(shown)),
        Ok("Empty".to_owned())
    );
    let unknown: Result<LentFields<Shape<'static>>, Malformed> = decoded(&[2, 0, 0, 0]);
    assert!(matches!(unknown, Err(Malformed::Variant(2))));
    // A field read as another type than the one it is lent as is refused, not guessed at.
    let mismatched = LentFields::<Rules<'static>>::new(0);
    assert!(matches!(
        Lent::lend(&mismatched).map(|rules: Rules<'_>| rules.limit),
        Err(Malformed::Lent)
    ));
}

fn pushed(numbers: &mut Vec<u8>, value: u8) -> usize {
    numbers.push(value);
    numbers.capacity()
}

#[test]
fn a_vector_lent_to_change_is_read_with_its_capacity_and_written_back_with_it() {
    // As the host writes `&mut vec![1, 2]` made with room for exactly two, with the size and
    // alignment of a `u8`, then a `u8`.
    let mut input = Input::new(&[
        2, 0, 0, 0, 1, 2, 2, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 3,
    ]);
    let held: Result<Vec<u8>, Malformed> = Decode::decode(&mut input);
    let value: Result<u8, Malformed> = Decode::decode(&mut input);
    let (Ok(mut held), Ok(value)) = (held, value) else {
        panic!("the arguments were not read");
    };
    assert_eq!(pushed(LentMut::lend(&mut held), value), 8);
    assert_eq!(
        encoded(&held),
        Ok(vec![
            3, 0, 0, 0, 1, 2, 3, 8, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0,
            0, 0
        ])
    );
}
