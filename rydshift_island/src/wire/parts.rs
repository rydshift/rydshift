//! The containers of the standard library, read and written part by part: each takes what reads
//! or writes a part, which an export says where the part is a value the island keeps, moved out of
//! where it is and back, and which is the part's codec everywhere else.

use crate::__rydshift_extern_std::collections::BTreeMap;
use crate::__rydshift_extern_std::convert::{TryFrom, TryInto};
use crate::__rydshift_extern_std::ops::{ControlFlow, Range};
use crate::__rydshift_extern_std::{boxed::Box, vec::Vec};

use super::{
    Decode, Encode, Input, Malformed, TooLong, encode_length, encode_vector_layout, valid_capacity,
};

pub fn take_option<Value>(
    input: &mut Input<'_>,
    value: impl FnOnce(&mut Input<'_>) -> Result<Value, Malformed>,
) -> Result<Option<Value>, Malformed> {
    match u8::decode(input)? {
        0 => Ok(None),
        1 => value(input).map(Some),
        byte => Err(Malformed::Tag(byte)),
    }
}

pub fn take_result<Value, Failure>(
    input: &mut Input<'_>,
    value: impl FnOnce(&mut Input<'_>) -> Result<Value, Malformed>,
    failure: impl FnOnce(&mut Input<'_>) -> Result<Failure, Malformed>,
) -> Result<Result<Value, Failure>, Malformed> {
    match u8::decode(input)? {
        0 => value(input).map(Ok),
        1 => failure(input).map(Err),
        byte => Err(Malformed::Tag(byte)),
    }
}

/// A `ControlFlow` in the order of its variants: what continues, then what breaks.
pub fn take_control_flow<Broken, Continued>(
    input: &mut Input<'_>,
    broken: impl FnOnce(&mut Input<'_>) -> Result<Broken, Malformed>,
    continued: impl FnOnce(&mut Input<'_>) -> Result<Continued, Malformed>,
) -> Result<ControlFlow<Broken, Continued>, Malformed> {
    match u8::decode(input)? {
        0 => continued(input).map(ControlFlow::Continue),
        1 => broken(input).map(ControlFlow::Break),
        byte => Err(Malformed::Tag(byte)),
    }
}

/// `length` elements. The length is what the bytes say, and is not trusted with an allocation: no
/// more is set aside ahead than the bytes left could hold if an element were one byte.
fn take_elements<Element>(
    input: &mut Input<'_>,
    length: usize,
    mut element: impl FnMut(&mut Input<'_>) -> Result<Element, Malformed>,
) -> Result<Vec<Element>, Malformed> {
    let mut elements = Vec::with_capacity(length.min(input.bytes.len()));
    for _ in 0..length {
        elements.push(element(input)?);
    }
    Ok(elements)
}

pub fn take_vec<Element>(
    input: &mut Input<'_>,
    element: impl FnMut(&mut Input<'_>) -> Result<Element, Malformed>,
) -> Result<Vec<Element>, Malformed> {
    let length = input.length()?;
    let elements = take_elements(input, length, element)?;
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

/// A boxed slice is its elements, as a slice is, with no room beyond them.
pub fn take_slice<Element>(
    input: &mut Input<'_>,
    element: impl FnMut(&mut Input<'_>) -> Result<Element, Malformed>,
) -> Result<Box<[Element]>, Malformed> {
    let length = input.length()?;
    take_elements(input, length, element).map(Vec::into_boxed_slice)
}

pub fn take_array<Element, const LENGTH: usize>(
    input: &mut Input<'_>,
    element: impl FnMut(&mut Input<'_>) -> Result<Element, Malformed>,
) -> Result<[Element; LENGTH], Malformed> {
    // As many elements are read as the array has.
    take_elements(input, LENGTH, element)?
        .try_into()
        .map_err(|_| Malformed::Truncated)
}

pub fn take_map<Key: Decode + Ord, Value>(
    input: &mut Input<'_>,
    mut value: impl FnMut(&mut Input<'_>) -> Result<Value, Malformed>,
) -> Result<BTreeMap<Key, Value>, Malformed> {
    let length = input.length()?;
    let mut map = BTreeMap::new();
    for _ in 0..length {
        let key = Key::decode(input)?;
        let held = value(input)?;
        // Each key follows the one before it, as a map's keys are written.
        if map.last_key_value().is_some_and(|(last, _)| *last >= key) {
            return Err(Malformed::Unordered);
        }
        map.insert(key, held);
    }
    Ok(map)
}

/// A range is its start, then its end.
pub fn take_range<Index>(
    input: &mut Input<'_>,
    mut index: impl FnMut(&mut Input<'_>) -> Result<Index, Malformed>,
) -> Result<Range<Index>, Malformed> {
    let start = index(input)?;
    Ok(start..index(input)?)
}

/// Writes `elements`, given back, as a vector's codec writes one, each element moved into
/// what `give` writes of it: a value the island keeps among it is held from then on.
pub fn give_vec<Element>(
    elements: Vec<Element>,
    output: &mut Vec<u8>,
    give: impl FnMut(Element, &mut Vec<u8>) -> Result<(), TooLong>,
) -> Result<(), TooLong> {
    let capacity = elements.capacity();
    give_elements(elements, output, give)?;
    encode_vector_layout::<Element>(capacity, output)
}

/// Writes `elements`, given back, as a slice's codec writes one, each moved as `give_vec`'s is.
pub fn give_slice<Element>(
    elements: Box<[Element]>,
    output: &mut Vec<u8>,
    give: impl FnMut(Element, &mut Vec<u8>) -> Result<(), TooLong>,
) -> Result<(), TooLong> {
    give_elements(elements.into_vec(), output, give)
}

fn give_elements<Element>(
    elements: Vec<Element>,
    output: &mut Vec<u8>,
    mut give: impl FnMut(Element, &mut Vec<u8>) -> Result<(), TooLong>,
) -> Result<(), TooLong> {
    encode_length(elements.len(), output)?;
    elements
        .into_iter()
        .try_for_each(|element| give(element, output))
}

/// Writes `map`, given back: its keys are compared by the standard library alone, so each is
/// written as it encodes, and its values move as `give_vec`'s elements do.
pub fn give_map<Key: Encode, Value>(
    map: BTreeMap<Key, Value>,
    output: &mut Vec<u8>,
    mut give: impl FnMut(Value, &mut Vec<u8>) -> Result<(), TooLong>,
) -> Result<(), TooLong> {
    encode_length(map.len(), output)?;
    map.into_iter().try_for_each(|(key, value)| {
        key.encode(output)?;
        give(value, output)
    })
}
