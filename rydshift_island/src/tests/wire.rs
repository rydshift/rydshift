//! The island's half of the byte codec: what it writes and what it refuses.

use std::collections::LinkedList;
use std::ops::Bound;
use std::{borrow::ToOwned, boxed::Box, string::String, string::ToString, vec, vec::Vec};

use crate::wire::{Decode, Encode, Fault, Input, Malformed, TooLong};

pub(super) fn encoded<Value: Encode + ?Sized>(value: &Value) -> Result<Vec<u8>, TooLong> {
    let mut output = Vec::new();
    value.encode(&mut output)?;
    Ok(output)
}

/// The one value `bytes` are, with none left over.
pub(super) fn decoded<Value: Decode>(bytes: &[u8]) -> Result<Value, Malformed> {
    let mut input = Input::new(bytes);
    let value = Value::decode(&mut input)?;
    input.finish()?;
    Ok(value)
}

#[test]
fn what_is_borrowed_is_written_as_what_it_borrows() {
    let text = "borrowed".to_owned();
    assert_eq!(encoded(text.as_str()), encoded(&text.as_str()));
    let numbers = vec![1_u16, 2];
    assert_eq!(encoded(numbers.as_slice()), encoded(&numbers.as_slice()));
    assert_eq!(encoded(&&numbers), encoded(&numbers));
    let mut owned = 7_u32;
    assert_eq!(encoded(&&mut owned), encoded(&7_u32));
    assert_eq!(encoded(&Box::new(7_u32)), encoded(&7_u32));
    assert_eq!(decoded::<Box<u32>>(&[7, 0, 0, 0]), Ok(Box::new(7)));
}

#[test]
fn a_tuple_is_its_fields_in_order_up_to_eight() {
    let eight = (1_u8, 2_u8, 3_u8, 4_u8, 5_u8, 6_u8, 7_u8, 8_u8);
    assert_eq!(encoded(&eight), Ok(vec![1, 2, 3, 4, 5, 6, 7, 8]));
    assert_eq!(decoded(&[1, 2, 3, 4, 5, 6, 7, 8]), Ok(eight));
    assert_eq!(decoded(&[9]), Ok((9_u8,)));
}

#[test]
fn a_vector_given_element_by_element_is_written_as_its_codec_writes_it() {
    let mut elements = Vec::with_capacity(6);
    elements.extend([(1_u16, 2_u8), (3, 4)]);
    let expected = encoded(&elements);
    let mut given = Vec::new();
    let written = crate::wire::parts::give_vec(elements, &mut given, |(left, right), output| {
        left.encode(output)?;
        right.encode(output)
    });
    assert_eq!(written, Ok(()));
    assert_eq!(Ok(given), expected);
    let mut empty = Vec::new();
    assert_eq!(
        crate::wire::parts::give_vec(Vec::<()>::new(), &mut empty, |(), _| Ok(())),
        Ok(())
    );
    assert_eq!(Ok(empty), encoded(&Vec::<()>::new()));
}

#[test]
fn a_container_taken_part_by_part_is_read_as_its_codec_reads_it() {
    let mut elements = Vec::with_capacity(6);
    elements.extend([1_u16, 2]);
    let bytes = encoded(&elements).unwrap_or_default();
    let taken = crate::wire::parts::take_vec(&mut Input::new(&bytes), u16::decode);
    assert_eq!(taken.as_ref().map(Vec::capacity), Ok(6));
    assert_eq!(taken, Ok(elements));
    let list = LinkedList::from([1_u8, 2]);
    let bytes = encoded(&list).unwrap_or_default();
    assert_eq!(
        crate::wire::sequences::take_list(&mut Input::new(&bytes), u8::decode),
        Ok(list)
    );
    assert_eq!(
        crate::wire::parts::take_array::<u8, 3>(&mut Input::new(&[1, 2]), u8::decode),
        Err(Malformed::Truncated)
    );
    assert_eq!(
        crate::wire::parts::take_control_flow(&mut Input::new(&[4]), u8::decode, u8::decode),
        Err(Malformed::Tag(4))
    );
}

#[test]
fn bytes_that_end_early_or_run_on_are_refused() {
    assert_eq!(decoded::<u32>(&[1, 2, 3]), Err(Malformed::Truncated));
    assert_eq!(decoded::<u8>(&[]), Err(Malformed::Truncated));
    assert_eq!(decoded::<u8>(&[1, 2]), Err(Malformed::Trailing(1)));
    assert_eq!(decoded::<()>(&[0, 0, 0]), Err(Malformed::Trailing(3)));
    assert_eq!(decoded::<[u16; 2]>(&[1, 0, 2]), Err(Malformed::Truncated));
    assert_eq!(decoded::<(u8, u16)>(&[1, 2]), Err(Malformed::Truncated));
    // A text of five bytes with three behind its length.
    assert_eq!(
        decoded::<String>(&[0, 5, 0, 0, 0, b'a', b'b', b'c']),
        Err(Malformed::Truncated)
    );
}

#[test]
fn bytes_that_are_no_value_of_the_type_are_refused() {
    assert_eq!(decoded::<bool>(&[2]), Err(Malformed::Bool(2)));
    assert_eq!(
        decoded::<char>(&[0, 0xD8, 0, 0]),
        Err(Malformed::Char(0xD800))
    );
    assert_eq!(
        decoded::<char>(&[0, 0, 0x11, 0]),
        Err(Malformed::Char(0x11_0000))
    );
    assert_eq!(
        decoded::<String>(&[0, 2, 0, 0, 0, 0xC3, 0x28]),
        Err(Malformed::Text)
    );
    assert_eq!(decoded::<Option<u8>>(&[2, 0]), Err(Malformed::Tag(2)));
    assert_eq!(decoded::<Result<u8, u8>>(&[7, 0]), Err(Malformed::Tag(7)));
    assert_eq!(
        decoded::<Bound<u8>>(&[3, 0, 0, 0]),
        Err(Malformed::Variant(3))
    );
}

#[test]
fn a_length_the_bytes_do_not_have_is_refused_without_room_being_made_for_it() {
    // Four thousand million elements, and one byte of them.
    let bytes = [0xFF, 0xFF, 0xFF, 0xEE, 1];
    assert_eq!(decoded::<Vec<u8>>(&bytes), Err(Malformed::Truncated));
    assert_eq!(decoded::<Vec<u64>>(&bytes), Err(Malformed::Truncated));
    assert_eq!(decoded::<Vec<String>>(&bytes), Err(Malformed::Truncated));
    assert_eq!(
        decoded::<String>(&[&[0][..], &bytes].concat()),
        Err(Malformed::Truncated)
    );
}

#[test]
fn a_fault_says_which_way_the_bytes_were_going() {
    assert_eq!(
        Fault::from(Malformed::Bool(3)).to_string(),
        "the island was handed arguments it cannot read: the byte 3 is not a bool"
    );
    assert_eq!(
        Fault::from(TooLong(5_000_000_000)).to_string(),
        "the island cannot write its answer: a length of 5000000000 is too long to cross"
    );
    assert_eq!(
        Malformed::Trailing(2).to_string(),
        "2 bytes are left after the last value"
    );
    assert_eq!(Malformed::Char(0xD800).to_string(), "0xd800 is not a char");
    assert_eq!(
        Malformed::Variant(9).to_string(),
        "the enum has no variant 9"
    );
}

/// What a function that borrows text is handed.
/// Numbers that look random and are the same on every run.
struct Sequence(u64);

impl Sequence {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }

    fn below(&mut self, bound: u64) -> usize {
        usize::try_from(self.next() % bound).unwrap_or(0)
    }

    fn text(&mut self) -> String {
        let letters = [
            'a',
            'Z',
            ' ',
            '\0',
            '\u{e9}',
            '\u{20AC}',
            '\u{1F600}',
            '\u{10FFFF}',
        ];
        (0..self.below(12))
            .filter_map(|_| letters.get(self.below(8)).copied())
            .collect()
    }
}

/// One of everything the codec knows, nested.
type Everything = (
    Vec<(u8, Option<String>, [i16; 2])>,
    Result<u64, Vec<bool>>,
    char,
    (i128, u32, f64),
    Option<Box<Vec<String>>>,
);

fn everything(sequence: &mut Sequence) -> Everything {
    let rows = (0..sequence.below(6))
        .map(|_| {
            let text = sequence.next().is_multiple_of(2).then(|| sequence.text());
            let pair = [sequence.next() as i16, sequence.next() as i16];
            (sequence.next() as u8, text, pair)
        })
        .collect();
    let outcome = if sequence.next().is_multiple_of(2) {
        Ok(sequence.next())
    } else {
        Err((0..sequence.below(5))
            .map(|_| sequence.next().is_multiple_of(2))
            .collect())
    };
    let letter = char::from_u32((sequence.next() % 0xD800) as u32).unwrap_or('?');
    let wide = (i128::from(sequence.next()) << 64) | i128::from(sequence.next());
    let numbers = (
        wide,
        sequence.next() as u32,
        f64::from_bits(sequence.next()),
    );
    let texts = (!sequence.next().is_multiple_of(3))
        .then(|| Box::new((0..sequence.below(4)).map(|_| sequence.text()).collect()));
    (rows, outcome, letter, numbers, texts)
}

#[test]
fn owned_values_keep_the_capacity_the_host_wrote() {
    let text = decoded::<String>(&[0, 3, 0, 0, 0, b'a', b'b', b'c', 12, 0, 0, 0, 0, 0, 0, 0]);
    assert_eq!(text.as_ref().map(String::capacity), Ok(12));

    let numbers = decoded::<Vec<u16>>(&[
        2, 0, 0, 0, 1, 0, 2, 0, 10, 0, 0, 0, 0, 0, 0, 0, 2, 0, 0, 0, 0, 0, 0, 0, 2, 0, 0, 0, 0, 0,
        0, 0,
    ]);
    assert_eq!(numbers.as_ref().map(Vec::capacity), Ok(10));

    let units = decoded::<Vec<()>>(&[
        2, 0, 0, 0, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0,
        0, 0, 0, 0, 0, 0,
    ]);
    assert_eq!(units.as_ref().map(Vec::capacity), Ok(usize::MAX));
}

#[test]
fn malformed_owned_capacities_are_refused() {
    assert_eq!(
        decoded::<String>(&[0, 2, 0, 0, 0, b'a', b'b', 1, 0, 0, 0, 0, 0, 0, 0]),
        Err(Malformed::Capacity)
    );
    assert_eq!(
        decoded::<Vec<u32>>(&[
            2, 0, 0, 0, 1, 0, 0, 0, 2, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 4, 0, 0, 0, 0, 0, 0, 0, 4,
            0, 0, 0, 0, 0, 0, 0,
        ]),
        Err(Malformed::Capacity)
    );
    let overflow = u64::try_from(isize::MAX.unsigned_abs() / 2)
        .unwrap_or(u64::MAX)
        .saturating_add(1);
    let mut bytes = vec![0, 0, 0, 0];
    bytes.extend(overflow.to_le_bytes());
    bytes.extend(2u64.to_le_bytes());
    bytes.extend(2u64.to_le_bytes());
    assert_eq!(decoded::<Vec<u16>>(&bytes), Err(Malformed::Capacity));
    // A capacity that fits the address space but that no allocator gives is refused, not
    // a reason to abort.
    let unallocatable = u64::try_from(isize::MAX.unsigned_abs() / 4).unwrap_or(u64::MAX);
    // Text in no copy, of no bytes.
    let mut text = vec![0, 0, 0, 0, 0];
    text.extend(unallocatable.to_le_bytes());
    assert_eq!(decoded::<String>(&text), Err(Malformed::Capacity));
    let mut numbers = vec![0, 0, 0, 0];
    numbers.extend(unallocatable.to_le_bytes());
    numbers.extend(2u64.to_le_bytes());
    numbers.extend(2u64.to_le_bytes());
    assert_eq!(decoded::<Vec<u16>>(&numbers), Err(Malformed::Capacity));
}

#[test]
fn every_start_of_a_value_is_refused_and_never_read_as_another() {
    let mut sequence = Sequence(0x2545_F491_4F6C_DD1D);
    for _ in 0..40 {
        let bytes = encoded(&everything(&mut sequence)).unwrap_or_default();
        for length in 0..bytes.len() {
            let start = bytes.get(..length).unwrap_or_default();
            assert!(
                decoded::<Everything>(start).is_err(),
                "{length} of {} bytes were read as a whole value",
                bytes.len()
            );
        }
    }
}

#[test]
fn a_fault_crosses_from_another_crates_codec_as_its_parts() {
    let faults = [
        Malformed::Truncated,
        Malformed::Trailing(usize::MAX),
        Malformed::Bool(7),
        Malformed::Char(0xD800),
        Malformed::Text,
        Malformed::Tag(2),
        Malformed::Variant(u32::MAX),
        Malformed::Capacity,
        Malformed::Tree,
        Malformed::Unknown(200),
        Malformed::Kind,
        Malformed::Moved,
        Malformed::Message,
        Malformed::IslandValue,
        Malformed::Proxy,
        Malformed::Zero,
        Malformed::Absent,
        Malformed::Shared,
        Malformed::Status(-1),
        Malformed::Status(256),
        Malformed::Nanoseconds(1_000_000_000),
        Malformed::Cell,
        Malformed::Length,
        Malformed::Table,
        Malformed::View,
    ];
    for fault in faults {
        let (kind, detail) = fault.parts();
        assert_eq!(Malformed::from_parts(kind, detail), fault);
    }
    // A kind this codec has no case for, or a number its case cannot hold, is kept as unknown.
    assert_eq!(Malformed::from_parts(24, 0), Malformed::Unknown(24));
    assert_eq!(Malformed::from_parts(2, 256), Malformed::Unknown(2));
    assert_eq!(Malformed::from_parts(6, u64::MAX), Malformed::Unknown(6));
}

#[test]
fn another_crates_codec_reads_on_from_what_is_left() -> Result<(), Malformed> {
    let bytes = [1, 0, 0, 0, 9, 8];
    let mut input = Input::new(&bytes);
    assert_eq!(u32::decode(&mut input)?, 1);
    assert_eq!(input.rest(), &[9, 8]);
    Ok(())
}

#[test]
fn text_that_lives_for_the_run_is_kept_once_for_each_text() {
    let bytes = [&[0][..], &3_u32.to_le_bytes(), b"key"].concat();
    let first: &'static str = decoded(&bytes).expect("the text decodes");
    let again: &'static str = decoded(&bytes).expect("the text decodes again");
    assert_eq!(first, "key");
    assert!(
        std::ptr::eq(first, again),
        "a text read again borrows the one kept"
    );
    let other: &'static str = decoded(&[&[0][..], &5_u32.to_le_bytes(), b"value"].concat())
        .expect("another text decodes");
    assert_eq!(other, "value");
    assert_eq!(
        decoded::<&'static str>(&[&[0][..], &1_u32.to_le_bytes(), &[0xff]].concat()),
        Err(Malformed::Text)
    );
}

#[test]
fn a_list_of_texts_that_lives_for_the_run_is_kept_once_for_each_list() {
    let text = |value: &str| {
        let length = u32::try_from(value.len()).unwrap_or(u32::MAX);
        [&[0][..], &length.to_le_bytes(), value.as_bytes()].concat()
    };
    let bytes = [&2_u32.to_le_bytes()[..], &text("first"), &text("second")].concat();
    let first: &'static [&'static str] = decoded(&bytes).expect("the list decodes");
    let again: &'static [&'static str] = decoded(&bytes).expect("the list decodes again");
    assert_eq!(first, ["first", "second"]);
    assert!(
        std::ptr::eq(first, again),
        "a list read again borrows the one kept"
    );
    let shorter: &'static [&'static str] =
        decoded(&[&1_u32.to_le_bytes()[..], &text("first")].concat())
            .expect("another list decodes");
    assert_eq!(shorter, ["first"]);
    assert!(
        first
            .first()
            .zip(shorter.first())
            .is_some_and(|(one, other)| std::ptr::eq(*one, *other)),
        "a text of another list borrows the one kept"
    );
}

#[test]
fn a_number_that_is_never_zero_is_its_integer_and_reads_no_zero() {
    let positive = std::num::NonZero::new(-7_i32);
    assert_eq!(
        positive.map(|value| encoded(&value)),
        Some(encoded(&-7_i32))
    );
    assert_eq!(
        decoded::<std::num::NonZero<i32>>(&(-7_i32).to_le_bytes()).map(std::num::NonZero::get),
        Ok(-7)
    );
    assert_eq!(
        decoded::<std::num::NonZero<u64>>(&0_u64.to_le_bytes()),
        Err(Malformed::Zero)
    );
}

#[test]
fn a_duration_reads_only_nanoseconds_of_less_than_a_second() {
    let read = |seconds: u64, beyond: u32| {
        let mut bytes = seconds.to_le_bytes().to_vec();
        bytes.extend(beyond.to_le_bytes());
        decoded::<std::time::Duration>(&bytes)
    };
    assert_eq!(read(u64::MAX, 999_999_999), Ok(std::time::Duration::MAX));
    assert_eq!(
        read(u64::MAX, 1_000_000_000),
        Err(Malformed::Nanoseconds(1_000_000_000))
    );
}

#[test]
fn an_exit_code_reads_only_a_status_a_byte_makes() {
    let read = |status: i32| decoded::<std::process::ExitCode>(&status.to_le_bytes());
    assert_eq!(read(255), Ok(std::process::ExitCode::from(255)));
    assert_eq!(read(256), Err(Malformed::Status(256)));
    assert_eq!(read(-1), Err(Malformed::Status(-1)));
    assert_eq!(
        encoded(&std::process::ExitCode::from(255)),
        Ok(255_i32.to_le_bytes().to_vec())
    );
}
