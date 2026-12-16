//! What an export holds of what it lends: each value a reference refers to, read and let go of
//! for the program, and what is changed given back.

use std::borrow::Cow;
use std::{borrow::ToOwned, boxed::Box, string::String, vec, vec::Vec};

use super::allocations::unplaced_text;
use super::wire::encoded;
use crate::wire::forget::Forget;
use crate::wire::lend::{Held, Lent};
use crate::wire::{Decode, Give, Input, Malformed, TooLong, decode_variant};

/// The one value `bytes` are, with what it borrows held in `held` and none left over.
pub(super) fn lent<'held, Value: Lent<'held>>(
    bytes: &[u8],
    held: &'held Held,
) -> Result<Value, Malformed> {
    let mut input = Input::new(bytes);
    let value = input.giving_up(|input| Value::lend(input, held))?;
    input.finish()?;
    Ok(value)
}

/// What the function left of what it was lent to change.
fn left(held: &Held) -> Result<Vec<u8>, TooLong> {
    let mut output = Vec::new();
    held.give_back(&mut output)?;
    Ok(output)
}

#[test]
fn what_a_reference_refers_to_is_held_for_the_call() {
    let held = Held::new();
    assert_eq!(lent(&unplaced_text("\u{e9}"), &held), Ok("\u{e9}"));
    assert_eq!(
        lent(&[2, 0, 0, 0, 1, 0, 2, 1], &held),
        Ok([1_u16, 258].as_slice())
    );
    assert_eq!(lent(&[7, 0], &held), Ok(&7_u16));
    assert_eq!(lent(&[7, 0], &held), Ok(&&7_u16));
    assert_eq!(
        lent::<&str>(&[&[0][..], &[1, 0, 0, 0, 0xFF]].concat(), &held),
        Err(Malformed::Text)
    );
}

#[test]
fn every_container_of_borrows_is_made_around_them() {
    let held = Held::new();
    let letter = |letter: u8| unplaced_text(&String::from(char::from(letter)));
    assert_eq!(lent(&[0], &held), Ok(None::<&str>));
    assert_eq!(
        lent(&[&[1][..], &letter(b'a')].concat(), &held),
        Ok(Some("a"))
    );
    assert_eq!(
        lent(&[&letter(b'b')[..], &[7]].concat(), &held),
        Ok(("b", 7_u8))
    );
    assert_eq!(
        lent(&[letter(b'c'), letter(b'd')].concat(), &held),
        Ok(["c", "d"])
    );
    assert_eq!(
        lent(&[&[1][..], &letter(b'e')].concat(), &held),
        Ok(Err::<u8, &str>("e"))
    );
    // A vector is read with the room it has: three texts' here, of a pointer and a length each.
    let texts: Vec<&str> = match lent(
        &[
            &2_u32.to_le_bytes()[..],
            &letter(b'f'),
            &letter(b'g'),
            &3_u64.to_le_bytes(),
            &16_u64.to_le_bytes(),
            &8_u64.to_le_bytes(),
        ]
        .concat(),
        &held,
    ) {
        Ok(texts) => texts,
        Err(malformed) => panic!("{malformed}"),
    };
    assert_eq!((texts.as_slice(), texts.capacity()), (&["f", "g"][..], 3));
    assert_eq!(
        lent(
            &[&2_u32.to_le_bytes()[..], &letter(b'h'), &letter(b'i')].concat(),
            &held
        ),
        Ok(["h", "i"].as_slice())
    );
    assert_eq!(
        lent(&[&0_u32.to_le_bytes()[..], &letter(b'j')].concat(), &held),
        Ok(Cow::Borrowed("j"))
    );
}

#[test]
fn what_is_owned_beside_a_borrow_is_the_functions_own() {
    let held = Held::new();
    let bytes = [text_owned("mine"), unplaced_text("k")].concat();
    let pair: Result<(String, &str), Malformed> = lent(&bytes, &held);
    assert_eq!(pair, Ok(("mine".to_owned(), "k")));
}

fn text_owned(text: &str) -> Vec<u8> {
    encoded(&text.to_owned()).unwrap_or_default()
}

/// A struct of the crate's that borrows, as the shim lends one.
#[derive(PartialEq, Debug)]
struct Rules<'text> {
    name: &'text str,
    limits: &'text [u8],
    limit: u8,
}

impl<'held> Lent<'held> for Rules<'held> {
    fn lend(input: &mut Input<'_>, held: &'held Held) -> Result<Self, Malformed> {
        Ok(Self {
            name: Lent::lend(input, held)?,
            limits: Lent::lend(input, held)?,
            limit: Lent::lend(input, held)?,
        })
    }
}

impl Forget for Rules<'_> {
    fn forget(self) {}
}

/// An enum of the crate's that borrows in one variant and not in another.
#[derive(PartialEq, Debug)]
enum Shape<'text> {
    Empty,
    Named {
        name: &'text str,
        rules: Rules<'text>,
    },
}

impl<'held> Lent<'held> for Shape<'held> {
    fn lend(input: &mut Input<'_>, held: &'held Held) -> Result<Self, Malformed> {
        match decode_variant(input)? {
            0 => Ok(Self::Empty),
            1 => Ok(Self::Named {
                name: Lent::lend(input, held)?,
                rules: Lent::lend(input, held)?,
            }),
            index => Err(Malformed::Variant(index)),
        }
    }
}

#[test]
fn a_struct_or_an_enum_is_lent_field_by_field() {
    let held = Held::new();
    let bytes = [
        &1_u32.to_le_bytes()[..],
        &[
            0, 1, 0, 0, 0, b'n', 0, 1, 0, 0, 0, b'r', 2, 0, 0, 0, 3, 4, 9,
        ],
    ]
    .concat();
    assert_eq!(
        lent(&bytes, &held),
        Ok(Shape::Named {
            name: "n",
            rules: Rules {
                name: "r",
                limits: &[3, 4],
                limit: 9
            }
        })
    );
    assert_eq!(lent(&[0, 0, 0, 0], &held), Ok(Shape::Empty));
    assert_eq!(
        lent::<Shape<'_>>(&[2, 0, 0, 0], &held),
        Err(Malformed::Variant(2))
    );
    let referenced: Result<&Rules<'_>, Malformed> = lent(&[0, 0, 0, 0, 0, 0, 0, 0, 0, 5], &held);
    assert_eq!(referenced.map(|rules| rules.limit), Ok(5));
}

#[test]
fn what_is_lent_to_change_is_given_back_as_the_function_left_it() {
    let held = Held::new();
    let count: &mut u16 = match lent(&[1, 0], &held) {
        Ok(count) => count,
        Err(malformed) => panic!("{malformed}"),
    };
    *count = 513;
    assert_eq!(left(&held), Ok(vec![1, 2]));
    // Given back once, nothing is left to give.
    assert_eq!(left(&held), Ok(Vec::new()));
}

#[test]
fn each_change_in_a_container_is_given_back_last_read_first() {
    let held = Held::new();
    type Parts<'held> = (Option<&'held mut u8>, &'held mut str, Option<&'held mut u8>);
    let parts: Result<Parts<'_>, Malformed> = lent(&[1, 5, 0, 2, 0, 0, 0, b'h', b'i', 0], &held);
    let Ok((Some(number), text, None)) = parts else {
        panic!("the parts were not read");
    };
    *number = 6;
    text.make_ascii_uppercase();
    assert_eq!(left(&held), Ok(vec![0, 2, 0, 0, 0, b'H', b'I', 6]));
}

#[test]
fn what_a_changed_value_borrows_is_held_until_it_is_given_back() {
    let held = Held::new();
    let word: &mut &str = match lent(&unplaced_text("ok"), &held) {
        Ok(word) => word,
        Err(malformed) => panic!("{malformed}"),
    };
    *word = word.get(1..).unwrap_or_default();
    assert_eq!(left(&held), Ok(vec![0, 1, 0, 0, 0, b'k']));
}

#[test]
fn a_vector_lent_to_change_is_read_with_its_capacity_and_written_back_with_it() {
    // As the host writes `&mut vec![1, 2]` made with room for exactly two, with the size and
    // alignment of a `u8`.
    let held = Held::new();
    let numbers: &mut Vec<u8> = match lent(
        &[
            2, 0, 0, 0, 1, 2, 2, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0,
            0,
        ],
        &held,
    ) {
        Ok(numbers) => numbers,
        Err(malformed) => panic!("{malformed}"),
    };
    numbers.push(3);
    assert_eq!(numbers.capacity(), 8);
    assert_eq!(
        left(&held),
        Ok(vec![
            3, 0, 0, 0, 1, 2, 3, 8, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0,
            0, 0
        ])
    );
}

#[test]
fn a_slice_lent_to_change_is_its_elements_alone() {
    let held = Held::new();
    let boxes: &mut [Box<u8>] = match lent(&[2, 0, 0, 0, 1, 2], &held) {
        Ok(boxes) => boxes,
        Err(malformed) => panic!("{malformed}"),
    };
    boxes.reverse();
    assert_eq!(left(&held), Ok(vec![2, 0, 0, 0, 2, 1]));
    let read: Result<Vec<u8>, Malformed> = Decode::decode(&mut Input::new(&[1, 0, 0, 0]));
    assert_eq!(read, Err(Malformed::Truncated));
    let mut written = Vec::new();
    assert_eq!(Give::give((), &mut written), Ok(()));
    assert!(written.is_empty());
}
