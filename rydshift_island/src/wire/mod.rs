//! How a value that is more than one value of the machine crosses an island's boundary: as
//! bytes, little-endian, in one order both sides know. This file is injected, as it is, into
//! the crate an island is compiled from, so it names nothing but `std` and nothing by its own
//! path.
//!
//! A number is its bytes. A `bool` is one byte, 0 or 1. A `char` is its scalar as a `u32`.
//! Text is its length in bytes as a `u32` and then its UTF-8. An owned string follows that with
//! its capacity as a `u64`. A sequence is its length as a `u32` and then its elements; an owned
//! vector follows those with its capacity, element size and element alignment as `u64`s, both
//! ways, so that a host that keeps no layout for a vector writes an alignment of 0. An array is
//! its elements alone, since its length is its type. An ordered map or set is its length as a
//! `u32` and then each key and its value, or each element, in order (`ordered`). Text of the
//! operating system and a path are bytes, borrowed as a slice and owned as a vector (`paths`).
//! A tuple is its fields in order. An `Option` is a byte, 0 for `None` and 1 for `Some`, and
//! then the value; a `Result` is a byte, 0 for `Ok` and 1 for `Err`, and then the value.
//! A value that stays in the island is the address the host holds it by (`handle`), and a
//! formatter is lent as how it formats and given back as what it wrote (`format`). An
//! `io::Error` is which it is and what it holds (`io`), its payload an error the island keeps
//! or one of the host's (`error`).
//!
//! The directory is injected as the module tree it is, so each child names its parent as
//! `super` and nothing else.

pub mod boxed;
pub mod composed;
pub mod error;
pub mod forget;
pub mod format;
pub mod give;
pub mod handle;
pub mod interned;
pub mod io;
pub mod lend;
pub mod messages;
pub mod ordered;
#[cfg(any(unix, target_os = "wasi"))]
pub mod paths;
pub mod payload;

use std::fmt;

pub use forget::Forget;
pub use give::Give;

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
    /// An owned value's capacity cannot hold its length or cannot be allocated.
    Capacity,
    /// An ordered collection's keys are not each greater than the one before.
    Unordered,
    /// What an export holds for a field it lends is not what the field's type holds.
    Lent,
    /// A linked crate's codec, which reads a type only that crate can build, found a fault of
    /// a kind this codec has no case for.
    Unknown(u8),
    /// Text names no `io::ErrorKind`.
    Kind,
    /// A kind and a message make no error the library makes.
    Message,
    /// An error the island kept was moved out of where the host holds it, which it was handed
    /// again.
    Moved,
}

impl Malformed {
    /// The fault as the kind it is and a number it carries, which another crate's codec rebuilds
    /// it from.
    pub fn parts(&self) -> (u8, u64) {
        let wide = |value: usize| u64::try_from(value).unwrap_or(u64::MAX);
        match self {
            Malformed::Truncated => (0, 0),
            Malformed::Trailing(count) => (1, wide(*count)),
            Malformed::Bool(byte) => (2, u64::from(*byte)),
            Malformed::Char(scalar) => (3, u64::from(*scalar)),
            Malformed::Text => (4, 0),
            Malformed::Tag(byte) => (5, u64::from(*byte)),
            Malformed::Variant(index) => (6, u64::from(*index)),
            Malformed::Capacity => (7, 0),
            Malformed::Unordered => (8, 0),
            Malformed::Lent => (9, 0),
            Malformed::Unknown(kind) => (10, u64::from(*kind)),
            Malformed::Kind => (11, 0),
            Malformed::Moved => (12, 0),
            Malformed::Message => (13, 0),
        }
    }

    /// The fault another crate's codec gave as `parts`.
    pub fn from_parts(kind: u8, detail: u64) -> Malformed {
        let unknown = Malformed::Unknown(kind);
        match kind {
            0 => Malformed::Truncated,
            1 => usize::try_from(detail).map_or(unknown, Malformed::Trailing),
            2 => u8::try_from(detail).map_or(unknown, Malformed::Bool),
            3 => u32::try_from(detail).map_or(unknown, Malformed::Char),
            4 => Malformed::Text,
            5 => u8::try_from(detail).map_or(unknown, Malformed::Tag),
            6 => u32::try_from(detail).map_or(unknown, Malformed::Variant),
            7 => Malformed::Capacity,
            8 => Malformed::Unordered,
            9 => Malformed::Lent,
            10 => u8::try_from(detail).map_or(unknown, Malformed::Unknown),
            11 => Malformed::Kind,
            12 => Malformed::Moved,
            13 => Malformed::Message,
            _ => unknown,
        }
    }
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
            Malformed::Capacity => formatter.write_str("the capacity is not valid for the value"),
            Malformed::Unordered => {
                formatter.write_str("an ordered collection's keys are not in order")
            }
            Malformed::Lent => formatter.write_str("a field is lent from what it does not hold"),
            Malformed::Unknown(kind) => {
                write!(
                    formatter,
                    "a linked crate's codec found a fault of kind {kind}"
                )
            }
            Malformed::Kind => formatter.write_str("text names no kind of an I/O error"),
            Malformed::Message => {
                formatter.write_str("a kind and a message make no error the library makes")
            }
            Malformed::Moved => {
                formatter.write_str("an error the island lent was handed over as one it owns")
            }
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

    /// What is left to read, which a linked crate's codec reads on from.
    pub fn rest(&self) -> &'bytes [u8] {
        self.bytes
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

numbers!(
    i8, i16, i32, i64, i128, isize, u8, u16, u32, u64, u128, usize, f32, f64
);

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
        self.as_str().encode(output)?;
        u64::try_from(self.capacity())
            .map_err(|_| TooLong(self.capacity()))?
            .encode(output)
    }
}

impl Decode for String {
    fn decode(input: &mut Input<'_>) -> Result<Self, Malformed> {
        let length = input.length()?;
        let bytes = input.take(length)?;
        let text = std::str::from_utf8(bytes).map_err(|_| Malformed::Text)?;
        let capacity = usize::try_from(u64::decode(input)?).map_err(|_| Malformed::Capacity)?;
        valid_capacity::<u8>(length, capacity)?;
        // A capacity there is no room for is malformed, not a reason to abort.
        let mut owned = String::new();
        owned
            .try_reserve_exact(capacity)
            .map_err(|_| Malformed::Capacity)?;
        owned.push_str(text);
        Ok(owned)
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
        self.as_slice().encode(output)?;
        encode_vector_layout::<Element>(self.capacity(), output)
    }
}

/// Writes `elements`, given back, as a vector's codec writes one, each element moved into
/// what `give` writes of it: a value the island keeps among it is held from then on.
pub fn give_vec<Element>(
    elements: Vec<Element>,
    output: &mut Vec<u8>,
    mut give: impl FnMut(Element, &mut Vec<u8>) -> Result<(), TooLong>,
) -> Result<(), TooLong> {
    let capacity = elements.capacity();
    encode_length(elements.len(), output)?;
    for element in elements {
        give(element, output)?;
    }
    encode_vector_layout::<Element>(capacity, output)
}

/// What follows a vector's elements: its capacity, and the size and alignment of an element.
fn encode_vector_layout<Element>(capacity: usize, output: &mut Vec<u8>) -> Result<(), TooLong> {
    let capacity = if std::mem::size_of::<Element>() == 0 {
        u64::MAX
    } else {
        u64::try_from(capacity).map_err(|_| TooLong(capacity))?
    };
    capacity.encode(output)?;
    u64::try_from(std::mem::size_of::<Element>())
        .map_err(|_| TooLong(std::mem::size_of::<Element>()))?
        .encode(output)?;
    u64::try_from(std::mem::align_of::<Element>())
        .map_err(|_| TooLong(std::mem::align_of::<Element>()))?
        .encode(output)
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
        let raw_capacity = u64::decode(input)?;
        // The host's layout of the elements, which this side knows as its own.
        let _size = u64::decode(input)?;
        let _alignment = u64::decode(input)?;
        let capacity = if std::mem::size_of::<Element>() == 0 && raw_capacity == u64::MAX {
            usize::MAX
        } else {
            usize::try_from(raw_capacity).map_err(|_| Malformed::Capacity)?
        };
        valid_capacity::<Element>(length, capacity)?;
        let mut exact = Vec::new();
        exact
            .try_reserve_exact(capacity)
            .map_err(|_| Malformed::Capacity)?;
        exact.extend(elements);
        Ok(exact)
    }
}

fn valid_capacity<Element>(length: usize, capacity: usize) -> Result<(), Malformed> {
    if capacity < length {
        return Err(Malformed::Capacity);
    }
    let size = std::mem::size_of::<Element>();
    if size != 0
        && capacity
            .checked_mul(size)
            .is_none_or(|bytes| bytes > isize::MAX.unsigned_abs())
    {
        return Err(Malformed::Capacity);
    }
    Ok(())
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

/// The number of an enum's variant, which goes before the variant's fields.
pub fn encode_variant(index: u32, output: &mut Vec<u8>) -> Result<(), TooLong> {
    index.encode(output)
}

pub fn decode_variant(input: &mut Input<'_>) -> Result<u32, Malformed> {
    u32::decode(input)
}
