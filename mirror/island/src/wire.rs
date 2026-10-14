//! How a value that is more than one value of the machine crosses an island's boundary: as
//! bytes, little-endian, in one order both sides know. This file is injected, as it is, into
//! the crate an island is compiled from, so it names nothing but `std` and nothing by its own
//! path.
//!
//! A number is its bytes. A `bool` is one byte, 0 or 1. A `char` is its scalar as a `u32`.
//! Text is its length in bytes as a `u32` and then its UTF-8. A sequence is its length as a
//! `u32` and then its elements; an array is its elements alone, since its length is its type.
//! A tuple is its fields in order. An `Option` is a byte, 0 for `None` and 1 for `Some`, and
//! then the value; a `Result` is a byte, 0 for `Ok` and 1 for `Err`, and then the value.

use std::fmt;

/// Why bytes are not the value they were read as. The host wrote them, so this is a fault
/// between the two halves of the codec and never one of the program.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Malformed {
    /// The bytes end inside a value.
    Truncated,
    /// Bytes are left after the last value.
    Trailing(usize),
    Bool(u8),
    Char(u32),
    /// Text that is not UTF-8.
    Text,
    /// The byte that says which case of an `Option` or a `Result` follows is neither.
    Tag(u8),
    /// An enum has no variant of this number.
    Variant(u32),
}

impl fmt::Display for Malformed {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Malformed::Truncated => formatter.write_str("the bytes end inside a value"),
            Malformed::Trailing(count) => {
                write!(formatter, "{count} bytes are left after the last value")
            }
            Malformed::Bool(byte) => write!(formatter, "the byte {byte} is not a bool"),
            Malformed::Char(scalar) => write!(formatter, "{scalar:#x} is not a char"),
            Malformed::Text => formatter.write_str("text is not UTF-8"),
            Malformed::Tag(byte) => write!(formatter, "the byte {byte} names no case"),
            Malformed::Variant(index) => write!(formatter, "the enum has no variant {index}"),
        }
    }
}

/// A sequence or a text with more elements than its length can say.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct TooLong(pub usize);

impl fmt::Display for TooLong {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "a length of {} is too long to cross", self.0)
    }
}

/// Why the bytes of a call could not be read or the bytes of its answer written.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Fault {
    Malformed(Malformed),
    TooLong(TooLong),
}

impl From<Malformed> for Fault {
    fn from(malformed: Malformed) -> Self {
        Fault::Malformed(malformed)
    }
}

impl From<TooLong> for Fault {
    fn from(too_long: TooLong) -> Self {
        Fault::TooLong(too_long)
    }
}

impl fmt::Display for Fault {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Fault::Malformed(malformed) => {
                write!(
                    formatter,
                    "the island was handed arguments it cannot read: {malformed}"
                )
            }
            Fault::TooLong(too_long) => {
                write!(formatter, "the island cannot write its answer: {too_long}")
            }
        }
    }
}

/// The bytes a call was handed, read from the front.
pub struct Input<'bytes> {
    bytes: &'bytes [u8],
}

impl<'bytes> Input<'bytes> {
    pub fn new(bytes: &'bytes [u8]) -> Self {
        Input { bytes }
    }

    fn take(&mut self, length: usize) -> Result<&'bytes [u8], Malformed> {
        let (taken, rest) = self
            .bytes
            .split_at_checked(length)
            .ok_or(Malformed::Truncated)?;
        self.bytes = rest;
        Ok(taken)
    }

    fn array<const LENGTH: usize>(&mut self) -> Result<[u8; LENGTH], Malformed> {
        self.take(LENGTH)?
            .try_into()
            .map_err(|_| Malformed::Truncated)
    }

    fn length(&mut self) -> Result<usize, Malformed> {
        usize::try_from(u32::decode(self)?).map_err(|_| Malformed::Truncated)
    }

    /// That every byte was read: a call is handed its arguments and nothing more.
    pub fn finish(self) -> Result<(), Malformed> {
        match self.bytes.len() {
            0 => Ok(()),
            left => Err(Malformed::Trailing(left)),
        }
    }
}

/// A value that can be written as the bytes it crosses as.
pub trait Encode {
    fn encode(&self, output: &mut Vec<u8>) -> Result<(), TooLong>;
}

/// A value that can be read from the bytes it crossed as.
pub trait Decode: Sized {
    fn decode(input: &mut Input<'_>) -> Result<Self, Malformed>;
}

fn encode_length(length: usize, output: &mut Vec<u8>) -> Result<(), TooLong> {
    u32::try_from(length)
        .map_err(|_| TooLong(length))?
        .encode(output)
}

macro_rules! numbers {
    ($($number:ty),*) => {$(
        impl Encode for $number {
            fn encode(&self, output: &mut Vec<u8>) -> Result<(), TooLong> {
                output.extend_from_slice(&self.to_le_bytes());
                Ok(())
            }
        }

        impl Decode for $number {
            fn decode(input: &mut Input<'_>) -> Result<Self, Malformed> {
                input.array().map(Self::from_le_bytes)
            }
        }
    )*};
}

numbers!(i8, i16, i32, i64, i128, u8, u16, u32, u64, u128, f32, f64);

impl Encode for bool {
    fn encode(&self, output: &mut Vec<u8>) -> Result<(), TooLong> {
        u8::from(*self).encode(output)
    }
}

impl Decode for bool {
    fn decode(input: &mut Input<'_>) -> Result<Self, Malformed> {
        match u8::decode(input)? {
            0 => Ok(false),
            1 => Ok(true),
            byte => Err(Malformed::Bool(byte)),
        }
    }
}

impl Encode for char {
    fn encode(&self, output: &mut Vec<u8>) -> Result<(), TooLong> {
        u32::from(*self).encode(output)
    }
}

impl Decode for char {
    fn decode(input: &mut Input<'_>) -> Result<Self, Malformed> {
        let scalar = u32::decode(input)?;
        char::from_u32(scalar).ok_or(Malformed::Char(scalar))
    }
}

impl Encode for () {
    fn encode(&self, _output: &mut Vec<u8>) -> Result<(), TooLong> {
        Ok(())
    }
}

impl Decode for () {
    fn decode(_input: &mut Input<'_>) -> Result<Self, Malformed> {
        Ok(())
    }
}

impl Encode for str {
    fn encode(&self, output: &mut Vec<u8>) -> Result<(), TooLong> {
        encode_length(self.len(), output)?;
        output.extend_from_slice(self.as_bytes());
        Ok(())
    }
}

impl Encode for String {
    fn encode(&self, output: &mut Vec<u8>) -> Result<(), TooLong> {
        self.as_str().encode(output)
    }
}

impl Decode for String {
    fn decode(input: &mut Input<'_>) -> Result<Self, Malformed> {
        let length = input.length()?;
        std::str::from_utf8(input.take(length)?)
            .map(str::to_owned)
            .map_err(|_| Malformed::Text)
    }
}

impl<Element: Encode> Encode for [Element] {
    fn encode(&self, output: &mut Vec<u8>) -> Result<(), TooLong> {
        encode_length(self.len(), output)?;
        self.iter().try_for_each(|element| element.encode(output))
    }
}

impl<Element: Encode> Encode for Vec<Element> {
    fn encode(&self, output: &mut Vec<u8>) -> Result<(), TooLong> {
        self.as_slice().encode(output)
    }
}

impl<Element: Decode> Decode for Vec<Element> {
    fn decode(input: &mut Input<'_>) -> Result<Self, Malformed> {
        let length = input.length()?;
        // The length is what the bytes say, and is not trusted with an allocation: no more
        // is set aside ahead than the bytes left could hold if an element were one byte.
        let mut elements = Vec::with_capacity(length.min(input.bytes.len()));
        for _ in 0..length {
            elements.push(Element::decode(input)?);
        }
        Ok(elements)
    }
}

impl<Element: Encode, const LENGTH: usize> Encode for [Element; LENGTH] {
    fn encode(&self, output: &mut Vec<u8>) -> Result<(), TooLong> {
        self.iter().try_for_each(|element| element.encode(output))
    }
}

impl<Element: Decode, const LENGTH: usize> Decode for [Element; LENGTH] {
    fn decode(input: &mut Input<'_>) -> Result<Self, Malformed> {
        let mut elements = Vec::with_capacity(LENGTH.min(input.bytes.len()));
        for _ in 0..LENGTH {
            elements.push(Element::decode(input)?);
        }
        // As many elements were read as the array has.
        elements.try_into().map_err(|_| Malformed::Truncated)
    }
}

impl<Value: Encode> Encode for Option<Value> {
    fn encode(&self, output: &mut Vec<u8>) -> Result<(), TooLong> {
        match self {
            None => 0_u8.encode(output),
            Some(value) => {
                1_u8.encode(output)?;
                value.encode(output)
            }
        }
    }
}

impl<Value: Decode> Decode for Option<Value> {
    fn decode(input: &mut Input<'_>) -> Result<Self, Malformed> {
        match u8::decode(input)? {
            0 => Ok(None),
            1 => Value::decode(input).map(Some),
            byte => Err(Malformed::Tag(byte)),
        }
    }
}

impl<Value: Encode, Failure: Encode> Encode for Result<Value, Failure> {
    fn encode(&self, output: &mut Vec<u8>) -> Result<(), TooLong> {
        match self {
            Ok(value) => {
                0_u8.encode(output)?;
                value.encode(output)
            }
            Err(failure) => {
                1_u8.encode(output)?;
                failure.encode(output)
            }
        }
    }
}

impl<Value: Decode, Failure: Decode> Decode for Result<Value, Failure> {
    fn decode(input: &mut Input<'_>) -> Result<Self, Malformed> {
        match u8::decode(input)? {
            0 => Value::decode(input).map(Ok),
            1 => Failure::decode(input).map(Err),
            byte => Err(Malformed::Tag(byte)),
        }
    }
}

impl<Value: Encode + ?Sized> Encode for &Value {
    fn encode(&self, output: &mut Vec<u8>) -> Result<(), TooLong> {
        (**self).encode(output)
    }
}

impl<Value: Encode + ?Sized> Encode for &mut Value {
    fn encode(&self, output: &mut Vec<u8>) -> Result<(), TooLong> {
        (**self).encode(output)
    }
}

impl<Value: Encode + ?Sized> Encode for Box<Value> {
    fn encode(&self, output: &mut Vec<u8>) -> Result<(), TooLong> {
        (**self).encode(output)
    }
}

impl<Value: Decode> Decode for Box<Value> {
    fn decode(input: &mut Input<'_>) -> Result<Self, Malformed> {
        Value::decode(input).map(Box::new)
    }
}

macro_rules! tuples {
    ($(($($field:ident $index:tt),+))*) => {$(
        impl<$($field: Encode),+> Encode for ($($field,)+) {
            fn encode(&self, output: &mut Vec<u8>) -> Result<(), TooLong> {
                $(self.$index.encode(output)?;)+
                Ok(())
            }
        }

        impl<$($field: Decode),+> Decode for ($($field,)+) {
            fn decode(input: &mut Input<'_>) -> Result<Self, Malformed> {
                Ok(($($field::decode(input)?,)+))
            }
        }
    )*};
}

tuples! {
    (First 0)
    (First 0, Second 1)
    (First 0, Second 1, Third 2)
    (First 0, Second 1, Third 2, Fourth 3)
    (First 0, Second 1, Third 2, Fourth 3, Fifth 4)
    (First 0, Second 1, Third 2, Fourth 3, Fifth 4, Sixth 5)
    (First 0, Second 1, Third 2, Fourth 3, Fifth 4, Sixth 5, Seventh 6)
    (First 0, Second 1, Third 2, Fourth 3, Fifth 4, Sixth 5, Seventh 6, Eighth 7)
}

/// A parameter that borrows: a reference, or something made of references. An export reads
/// what such a parameter borrows into a value it holds for the length of the call, and
/// lends that to the function as the parameter the function declares.
pub trait Lent<'held>: Sized {
    /// What the export holds.
    type Held: Decode;

    fn lend(held: &'held Self::Held) -> Self;
}

impl<'held, Value: Decode> Lent<'held> for &'held Value {
    type Held = Value;

    fn lend(held: &'held Value) -> Self {
        held
    }
}

impl<'held> Lent<'held> for &'held str {
    type Held = String;

    fn lend(held: &'held String) -> Self {
        held.as_str()
    }
}

impl<'held, Element: Decode> Lent<'held> for &'held [Element] {
    type Held = Vec<Element>;

    fn lend(held: &'held Vec<Element>) -> Self {
        held.as_slice()
    }
}

impl<'held, Value: Lent<'held>> Lent<'held> for Option<Value> {
    type Held = Option<Value::Held>;

    fn lend(held: &'held Self::Held) -> Self {
        held.as_ref().map(Value::lend)
    }
}

/// A parameter that borrows to change. The export holds what it borrows, lends that for
/// the call, and writes it back afterwards, so that what the function changed is changed
/// for whoever lent it.
pub trait LentMut<'held>: Sized {
    /// What the export holds.
    type Held: Decode + Encode;

    fn lend(held: &'held mut Self::Held) -> Self;
}

impl<'held, Value: Decode + Encode> LentMut<'held> for &'held mut Value {
    type Held = Value;

    fn lend(held: &'held mut Value) -> Self {
        held
    }
}

impl<'held, Element: Decode + Encode> LentMut<'held> for &'held mut [Element] {
    type Held = Vec<Element>;

    fn lend(held: &'held mut Vec<Element>) -> Self {
        held.as_mut_slice()
    }
}

/// A number beside a borrow is lent as itself.
macro_rules! lent_as_themselves {
    ($($scalar:ty),*) => {$(
        impl<'held> Lent<'held> for $scalar {
            type Held = $scalar;

            fn lend(held: &'held $scalar) -> Self {
                *held
            }
        }
    )*};
}

lent_as_themselves!(
    bool, char, i8, i16, i32, i64, i128, u8, u16, u32, u64, u128, f32, f64
);

macro_rules! lent_tuples {
    ($(($($field:ident $index:tt),+))*) => {$(
        impl<'held, $($field: Lent<'held>),+> Lent<'held> for ($($field,)+) {
            type Held = ($($field::Held,)+);

            fn lend(held: &'held Self::Held) -> Self {
                ($($field::lend(&held.$index),)+)
            }
        }
    )*};
}

lent_tuples! {
    (First 0)
    (First 0, Second 1)
    (First 0, Second 1, Third 2)
    (First 0, Second 1, Third 2, Fourth 3)
    (First 0, Second 1, Third 2, Fourth 3, Fifth 4)
    (First 0, Second 1, Third 2, Fourth 3, Fifth 4, Sixth 5)
    (First 0, Second 1, Third 2, Fourth 3, Fifth 4, Sixth 5, Seventh 6)
    (First 0, Second 1, Third 2, Fourth 3, Fifth 4, Sixth 5, Seventh 6, Eighth 7)
}

/// The number of an enum's variant, which goes before the variant's fields.
pub fn encode_variant(index: u32, output: &mut Vec<u8>) -> Result<(), TooLong> {
    index.encode(output)
}

pub fn decode_variant(input: &mut Input<'_>) -> Result<u32, Malformed> {
    u32::decode(input)
}
