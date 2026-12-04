//! The island's half of the byte codec, against the corpus both halves share.

use std::borrow::Cow;
use std::collections::{BTreeMap, BTreeSet};
use std::ffi::OsString;
use std::fmt::Debug;
use std::os::unix::ffi::OsStringExt;
use std::path::PathBuf;

use crate::wire::{Decode, Encode, Fault, Input, Malformed, TooLong};

const CORPUS: &str = include_str!("../../corpus.txt");

/// The lines of the corpus as a name, a type and bytes in hexadecimal.
fn lines() -> impl Iterator<Item = (&'static str, &'static str, &'static str, &'static str)> {
    CORPUS
        .lines()
        .filter(|line| !line.starts_with('#'))
        .filter_map(|line| {
            let mut fields = line.split(' ');
            Some((
                fields.next()?,
                fields.next()?,
                fields.next()?,
                fields.next()?,
            ))
        })
}

fn unhex(hex: &str) -> Option<Vec<u8>> {
    if hex == "-" {
        return Some(Vec::new());
    }
    (0..hex.len())
        .step_by(2)
        .map(|start| u8::from_str_radix(hex.get(start..start + 2)?, 16).ok())
        .collect()
}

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

/// Checks the corpus line `name` against `value`, both ways, and notes that it was checked.
fn crosses<Value: Encode + Decode + PartialEq + Debug>(
    checked: &mut Vec<&'static str>,
    name: &'static str,
    ty: &str,
    value: Value,
) {
    let line = lines().find(|(found, found_ty, _, _)| *found == name && *found_ty == ty);
    assert!(line.is_some(), "the corpus has no `{name}` of type `{ty}`");
    let (_, _, into_hex, from_hex) = line.unwrap_or(("", "", "", ""));
    let into = unhex(into_hex).unwrap_or_default();
    let from = unhex(from_hex).unwrap_or_default();
    assert_eq!(encoded(&value), Ok(from.clone()), "`{name}` as bytes");
    // The bytes of what was read say more than its equality does: a zero keeps its sign.
    assert_eq!(
        decoded::<Value>(&into).map(|read| encoded(&read)),
        Ok(Ok(from.clone())),
        "`{name}` read and written again"
    );
    assert_eq!(decoded::<Value>(&into), Ok(value), "`{name}` from bytes");
    checked.push(name);
}

/// Checks the corpus line `name` against `value`, which only comes from the island.
fn given_back<Value: Encode>(
    checked: &mut Vec<&'static str>,
    name: &'static str,
    ty: &str,
    value: Value,
) {
    let line = lines().find(|(found, found_ty, _, _)| *found == name && *found_ty == ty);
    assert!(line.is_some(), "the corpus has no `{name}` of type `{ty}`");
    let (_, _, _, from_hex) = line.unwrap_or(("", "", "", ""));
    assert_eq!(
        encoded(&value),
        Ok(unhex(from_hex).unwrap_or_default()),
        "`{name}` as bytes"
    );
    checked.push(name);
}

#[test]
fn every_line_of_the_corpus_is_the_value_it_is_here() {
    let mut checked = Vec::new();
    let seen = &mut checked;
    crosses(seen, "byte", "u8", 255_u8);
    crosses(seen, "negative", "i32", -2_i32);
    crosses(seen, "short", "i16", i16::MIN);
    crosses(seen, "wide", "u64", 1_u64 << 63);
    crosses(seen, "signed_wide", "i64", i64::MIN);
    crosses(seen, "widest", "u128", u128::MAX - 1);
    crosses(seen, "lowest", "i128", i128::MIN);
    crosses(seen, "single", "f32", 1.5_f32);
    crosses(seen, "negative_zero", "f64", -0.0_f64);
    crosses(seen, "smallest", "f64", 5e-324_f64);
    crosses(seen, "truth", "bool", true);
    crosses(seen, "falsehood", "bool", false);
    crosses(seen, "letter", "char", '\u{1F600}');
    crosses(seen, "null_letter", "char", '\0');
    crosses(seen, "text", "text", "h\u{e9}llo \u{1F600}".to_owned());
    crosses(seen, "empty_text", "text", String::new());
    crosses(seen, "bytes", "vec_u8", vec![1_u8, 2, 3]);
    crosses(seen, "no_bytes", "vec_u8", Vec::<u8>::new());
    crosses(
        seen,
        "nested",
        "vec_vec_u16",
        vec![vec![1_u16], vec![], vec![2, 3]],
    );
    crosses(seen, "pair", "tuple_i8_text", (-1_i8, "a".to_owned()));
    crosses(seen, "triple", "array_u16_3", [1_u16, 2, 3]);
    crosses(seen, "some", "option_u32", Some(7_u32));
    crosses(seen, "none", "option_u32", None::<u32>);
    crosses(seen, "some_none", "option_option_bool", Some(None::<bool>));
    crosses(seen, "some_some", "option_option_bool", Some(Some(true)));
    crosses(seen, "ok", "result_u8_text", Ok::<u8, String>(9));
    crosses(
        seen,
        "err",
        "result_u8_text",
        Err::<u8, String>("no".to_owned()),
    );
    crosses(seen, "unit", "unit", ());
    crosses(
        seen,
        "texts",
        "vec_text",
        vec![String::new(), "\u{20AC}".to_owned()],
    );
    crosses(
        seen,
        "tree",
        "btreemap_u8_text",
        BTreeMap::from([(1_u8, "a".to_owned()), (2, String::new())]),
    );
    crosses(
        seen,
        "empty_tree",
        "btreemap_u8_text",
        BTreeMap::<u8, String>::new(),
    );
    crosses(seen, "set", "btreeset_u16", BTreeSet::from([3_u16, 1]));
    crosses(
        seen,
        "path",
        "pathbuf",
        PathBuf::from(OsString::from_vec(vec![b'a', b'/', b'b'])),
    );
    crosses(
        seen,
        "unspoken_path",
        "pathbuf",
        PathBuf::from(OsString::from_vec(vec![0xFF, b'/'])),
    );
    given_back(seen, "borrowed_cow", "cow_text", Cow::Borrowed("ab"));
    given_back(
        seen,
        "owned_cow",
        "cow_text",
        Cow::<str>::Owned("ab".to_owned()),
    );
    crosses(seen, "boxed_text", "box_text", Box::<str>::from("ab"));
    crosses(
        seen,
        "boxed_slice",
        "box_slice_u16",
        Box::<[u16]>::from([1, 2]),
    );
    crosses(seen, "range", "range_u32", 3_u32..7);
    let named: Vec<&str> = lines().map(|(name, _, _, _)| name).collect();
    assert_eq!(checked, named, "a line of the corpus is checked by no half");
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
    let written = crate::wire::give_vec(elements, &mut given, |(left, right), output| {
        left.encode(output)?;
        right.encode(output)
    });
    assert_eq!(written, Ok(()));
    assert_eq!(Ok(given), expected);
    let mut empty = Vec::new();
    assert_eq!(
        crate::wire::give_vec(Vec::<()>::new(), &mut empty, |(), _| Ok(())),
        Ok(())
    );
    assert_eq!(Ok(empty), encoded(&Vec::<()>::new()));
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
        decoded::<String>(&[5, 0, 0, 0, b'a', b'b', b'c']),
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
        decoded::<String>(&[2, 0, 0, 0, 0xC3, 0x28]),
        Err(Malformed::Text)
    );
    assert_eq!(decoded::<Option<u8>>(&[2, 0]), Err(Malformed::Tag(2)));
    assert_eq!(decoded::<Result<u8, u8>>(&[7, 0]), Err(Malformed::Tag(7)));
    // Keys written out of order, or twice.
    assert_eq!(
        decoded::<BTreeSet<u8>>(&[2, 0, 0, 0, 3, 1]),
        Err(Malformed::Unordered)
    );
    assert_eq!(
        decoded::<BTreeMap<u8, u8>>(&[2, 0, 0, 0, 1, 9, 1, 9]),
        Err(Malformed::Unordered)
    );
}

#[test]
fn a_length_the_bytes_do_not_have_is_refused_without_room_being_made_for_it() {
    // Four thousand million elements, and one byte of them.
    let bytes = [0xFF, 0xFF, 0xFF, 0xEE, 1];
    assert_eq!(decoded::<Vec<u8>>(&bytes), Err(Malformed::Truncated));
    assert_eq!(decoded::<Vec<u64>>(&bytes), Err(Malformed::Truncated));
    assert_eq!(decoded::<Vec<String>>(&bytes), Err(Malformed::Truncated));
    assert_eq!(decoded::<String>(&bytes), Err(Malformed::Truncated));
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
    let text = decoded::<String>(&[3, 0, 0, 0, b'a', b'b', b'c', 12, 0, 0, 0, 0, 0, 0, 0]);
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
        decoded::<String>(&[2, 0, 0, 0, b'a', b'b', 1, 0, 0, 0, 0, 0, 0, 0]),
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
    let mut text = vec![0, 0, 0, 0];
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
        Malformed::Unordered,
        Malformed::Lent,
        Malformed::Unknown(200),
        Malformed::Kind,
        Malformed::Moved,
        Malformed::Message,
    ];
    for fault in faults {
        let (kind, detail) = fault.parts();
        assert_eq!(Malformed::from_parts(kind, detail), fault);
    }
    // A kind this codec has no case for, or a number its case cannot hold, is kept as unknown.
    assert_eq!(Malformed::from_parts(14, 0), Malformed::Unknown(14));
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
    let bytes = [&3_u32.to_le_bytes()[..], b"key"].concat();
    let first: &'static str = decoded(&bytes).expect("the text decodes");
    let again: &'static str = decoded(&bytes).expect("the text decodes again");
    assert_eq!(first, "key");
    assert!(
        std::ptr::eq(first, again),
        "a text read again borrows the one kept"
    );
    let other: &'static str =
        decoded(&[&5_u32.to_le_bytes()[..], b"value"].concat()).expect("another text decodes");
    assert_eq!(other, "value");
    assert_eq!(
        decoded::<&'static str>(&[&1_u32.to_le_bytes()[..], &[0xff]].concat()),
        Err(Malformed::Text)
    );
}
