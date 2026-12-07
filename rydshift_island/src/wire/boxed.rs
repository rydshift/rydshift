//! Boxes, of a value, of text and of a slice, and ranges.

use super::{Decode, Encode, Input, Malformed, TooLong};
use crate::__rydshift_extern_std::{boxed::Box, vec::Vec};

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

/// A boxed `str` is its text, with no room beyond it.
impl Decode for Box<str> {
    fn decode(input: &mut Input<'_>) -> Result<Self, Malformed> {
        let length = input.length()?;
        let text = std::str::from_utf8(input.take(length)?).map_err(|_| Malformed::Text)?;
        Ok(Box::from(text))
    }
}

/// A boxed slice is its elements, as a slice is, with no room beyond them.
impl<Element: Decode> Decode for Box<[Element]> {
    fn decode(input: &mut Input<'_>) -> Result<Self, Malformed> {
        let length = input.length()?;
        // The length is what the bytes say, and is not trusted with an allocation.
        let mut elements = Vec::with_capacity(length.min(input.bytes.len()));
        for _ in 0..length {
            elements.push(Element::decode(input)?);
        }
        Ok(elements.into_boxed_slice())
    }
}

/// A range is its start, then its end.
impl<Index: Encode> Encode for std::ops::Range<Index> {
    fn encode(&self, output: &mut Vec<u8>) -> Result<(), TooLong> {
        self.start.encode(output)?;
        self.end.encode(output)
    }
}

impl<Index: Decode> Decode for std::ops::Range<Index> {
    fn decode(input: &mut Input<'_>) -> Result<Self, Malformed> {
        let start = Index::decode(input)?;
        Ok(start..Index::decode(input)?)
    }
}
