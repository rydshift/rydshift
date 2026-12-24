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

pub mod addresses;
pub mod allocations;
pub mod boxed;
pub mod cells;
pub mod composed;
pub mod duration;
pub mod error;
pub mod exit_code;
pub mod forget;
pub mod format;
pub mod give;
pub mod handle;
pub mod io_slice;
// Only an island's standard library hands over how its collections are laid out.
pub mod gathered;
#[cfg(rydshift_tables)]
pub mod hashed;
pub mod held;
pub mod homes;
pub mod input;
pub mod interned;
pub mod io;
pub mod island_values;
pub mod kept;
pub mod lend;
pub mod lent_out;
pub mod lent_parts;
pub mod lent_values;
pub mod lent_where;
pub mod located;
pub mod messages;
pub mod objects;
#[cfg(rydshift_tables)]
pub mod ordered;
pub mod ordering;
pub mod parts;
#[cfg(any(unix, target_os = "wasi"))]
pub mod paths;
pub mod payload;
pub mod places;
pub mod primitive;
pub mod proxy;
pub mod sequences;
pub mod shared;
pub mod tuples;
pub mod wrapped;

use crate::__rydshift_extern_std::convert::TryFrom;
use crate::__rydshift_extern_std::fmt;
use crate::__rydshift_extern_std::{string::String, vec::Vec};

pub use self::forget::Forget;
pub use self::give::Give;
pub use self::input::{Handing, Input};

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
    /// An ordered collection's entries are not as many as the nodes of its tree hold.
    Tree,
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
    /// The program named a value of the island's by an entry that holds none, or another way.
    IslandValue,
    /// The host holds no value of the program's, or no slot's implementations, by an entry the
    /// island named.
    Proxy,
    /// A `NonZero` reads as zero.
    Zero,
    /// A value of a type that has none.
    Absent,
    /// A shared allocation's link names one of another type, or one neither side holds, or its
    /// text is read over with text of another length.
    Shared,
    /// An exit code's status is none a `u8` makes.
    Status(i32),
    /// A hash map or set's entries are not where its table has them.
    Table,
    /// A cell's number names none of its type, or one already lent apart from the value that
    /// holds it.
    Cell,
    /// A duration's nanoseconds beyond its seconds are a second or more.
    Nanoseconds(u32),
    /// What the program left of a slice or a text it was lent to change is of another length.
    Length,
    /// A buffer of vectored io the program left views bytes past the end of the buffer it names,
    /// or bytes another views too.
    View,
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
            Malformed::Tree => (8, 0),
            Malformed::Unknown(kind) => (9, u64::from(*kind)),
            Malformed::Kind => (10, 0),
            Malformed::Moved => (11, 0),
            Malformed::Message => (12, 0),
            Malformed::IslandValue => (13, 0),
            Malformed::Proxy => (14, 0),
            Malformed::Zero => (15, 0),
            Malformed::Shared => (16, 0),
            Malformed::Status(status) => (17, u64::from(status.cast_unsigned())),
            Malformed::Table => (18, 0),
            Malformed::Nanoseconds(count) => (19, u64::from(*count)),
            Malformed::Cell => (20, 0),
            Malformed::Length => (22, 0),
            Malformed::Absent => (21, 0),
            Malformed::View => (23, 0),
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
            8 => Malformed::Tree,
            9 => u8::try_from(detail).map_or(unknown, Malformed::Unknown),
            10 => Malformed::Kind,
            11 => Malformed::Moved,
            12 => Malformed::Message,
            13 => Malformed::IslandValue,
            14 => Malformed::Proxy,
            15 => Malformed::Zero,
            16 => Malformed::Shared,
            17 => u32::try_from(detail)
                .map(u32::cast_signed)
                .map_or(unknown, Malformed::Status),
            18 => Malformed::Table,
            19 => u32::try_from(detail).map_or(unknown, Malformed::Nanoseconds),
            20 => Malformed::Cell,
            22 => Malformed::Length,
            21 => Malformed::Absent,
            23 => Malformed::View,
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
            Malformed::Tree => formatter
                .write_str("an ordered collection's entries are not as many as its nodes hold"),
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
            Malformed::IslandValue => formatter
                .write_str("an entry names no value of the island's held the way it is read"),
            Malformed::Proxy => formatter
                .write_str("an entry names no value of the program's, or no slot's implementations, the host holds"),
            Malformed::Absent => formatter.write_str("a type with no values has one"),
            Malformed::Zero => formatter.write_str("a number that is never zero reads as zero"),
            Malformed::Shared => formatter.write_str(
                "a shared allocation's link names none of its type, or its text changed length",
            ),
            Malformed::Status(status) => {
                write!(formatter, "the status {status} is not an exit code's")
            }
            Malformed::Table => {
                formatter.write_str("a hash map's entries are not where its table has them")
            }
            Malformed::Length => formatter.write_str(
                "what it was lent to change came back with another length",
            ),
            Malformed::Cell => formatter.write_str(
                "a cell is not lent under its number, or was lent alone before the value that holds it",
            ),
            Malformed::View => formatter.write_str(
                "a buffer of vectored io views bytes past its buffer's end, or bytes another views",
            ),
            Malformed::Nanoseconds(count) => write!(
                formatter,
                "{count} nanoseconds are a second or more, beyond a duration's seconds"
            ),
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

/// A value that can be written as the bytes it crosses as.
pub trait Encode {
    fn encode(&self, output: &mut Vec<u8>) -> Result<(), TooLong>;
}

/// A value that can be read from the bytes it crossed as.
pub trait Decode: Sized {
    fn decode(input: &mut Input<'_>) -> Result<Self, Malformed>;

    /// Where the value `input` has next is, where the island keeps it by itself in a box an `Arc`
    /// or an `Rc` is made of (`handle`): none of one that is read.
    fn kept(_input: &Input<'_>) -> Option<*const Self> {
        None
    }

    /// Reads where the island keeps the value `input` has next, which a reference to it borrows
    /// where it is: none of one that crosses as its value, which nothing reads.
    fn referred(_input: &mut Input<'_>) -> Result<Option<*mut Self>, Malformed> {
        Ok(None)
    }

    /// As `referred`, of a value a shared reference borrows, which may be one that is no place.
    fn borrowed(input: &mut Input<'_>) -> Result<Option<*const Self>, Malformed> {
        Self::referred(input).map(|found| found.map(<*mut Self>::cast_const))
    }
}

fn encode_length(length: usize, output: &mut Vec<u8>) -> Result<(), TooLong> {
    u32::try_from(length)
        .map_err(|_| TooLong(length))?
        .encode(output)
}

impl Encode for str {
    fn encode(&self, output: &mut Vec<u8>) -> Result<(), TooLong> {
        allocations::write_placement(self, output)?;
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
        let (_, text, capacity) = read_string(input)?;
        owned_string(text, capacity)
    }
}

/// The text of a string as it crosses, where the program's buffer of it is, where that says, and
/// the capacity of the buffer.
fn read_string<'bytes>(
    input: &mut Input<'bytes>,
) -> Result<(Option<allocations::Placement>, &'bytes str, usize), Malformed> {
    let placement = allocations::read_placement(input)?;
    let length = input.length()?;
    let text = std::str::from_utf8(input.take(length)?).map_err(|_| Malformed::Text)?;
    let capacity = usize::try_from(u64::decode(input)?).map_err(|_| Malformed::Capacity)?;
    valid_capacity::<u8>(length, capacity)?;
    Ok((placement, text, capacity))
}

/// `text` in a buffer of `capacity` bytes. A capacity there is no room for is malformed, not a
/// reason to abort.
fn owned_string(text: &str, capacity: usize) -> Result<String, Malformed> {
    let mut owned = String::new();
    owned
        .try_reserve_exact(capacity)
        .map_err(|_| Malformed::Capacity)?;
    owned.push_str(text);
    Ok(owned)
}

/// A slice says where in the program's allocation it is, where it is of what the program lent, so
/// the program finds its own there; one of the island's own lent a program that reads addresses
/// says where it lies.
impl<Element: Encode> Encode for [Element] {
    fn encode(&self, output: &mut Vec<u8>) -> Result<(), TooLong> {
        match allocations::lent_run(self) {
            Some((allocation, first)) => {
                allocations::placed_run_length(self.len())?.encode(output)?;
                allocations::write_placed(allocation, first, output)?;
            }
            None if lent_where::is_addressed() => allocations::write_island_run(self, output)?,
            None => encode_length(self.len(), output)?,
        }
        self.iter().try_for_each(|element| element.encode(output))
    }
}

impl<Element: Encode> Encode for Vec<Element> {
    fn encode(&self, output: &mut Vec<u8>) -> Result<(), TooLong> {
        // A vector is a value of its own, wherever its elements are; one a program that reads
        // addresses is handed says where its buffer lies.
        if lent_where::is_addressed() {
            allocations::write_island_run(self, output)?;
        } else {
            encode_length(self.len(), output)?;
        }
        self.iter().try_for_each(|element| element.encode(output))?;
        encode_vector_layout::<Element>(self.capacity(), output)
    }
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
        parts::take_vec(input, Element::decode)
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
        parts::take_array(input, Element::decode)
    }
}

/// The number of an enum's variant, which goes before the variant's fields.
pub fn encode_variant(index: u32, output: &mut Vec<u8>) -> Result<(), TooLong> {
    index.encode(output)
}

pub fn decode_variant(input: &mut Input<'_>) -> Result<u32, Malformed> {
    u32::decode(input)
}
