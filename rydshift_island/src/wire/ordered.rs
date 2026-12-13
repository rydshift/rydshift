//! An ordered map or set: its length as a `u32`, then each key and its value, or each element,
//! in order. Its keys are compared by the standard library alone, so building it again compares
//! them where the program cannot see.

use crate::__rydshift_extern_std::collections::{BTreeMap, BTreeSet};
use crate::__rydshift_extern_std::vec::Vec;

use super::parts::take_map;
use super::{Decode, Encode, Input, Malformed, TooLong, encode_length};

impl<Key: Encode, Value: Encode> Encode for BTreeMap<Key, Value> {
    fn encode(&self, output: &mut Vec<u8>) -> Result<(), TooLong> {
        encode_length(self.len(), output)?;
        self.iter().try_for_each(|(key, value)| {
            key.encode(output)?;
            value.encode(output)
        })
    }
}

impl<Key: Decode + Ord, Value: Decode> Decode for BTreeMap<Key, Value> {
    fn decode(input: &mut Input<'_>) -> Result<Self, Malformed> {
        take_map(input, Value::decode)
    }
}

impl<Element: Encode> Encode for BTreeSet<Element> {
    fn encode(&self, output: &mut Vec<u8>) -> Result<(), TooLong> {
        encode_length(self.len(), output)?;
        self.iter().try_for_each(|element| element.encode(output))
    }
}

impl<Element: Decode + Ord> Decode for BTreeSet<Element> {
    fn decode(input: &mut Input<'_>) -> Result<Self, Malformed> {
        let length = input.length()?;
        let mut set = BTreeSet::new();
        for _ in 0..length {
            let element = Element::decode(input)?;
            if set.last().is_some_and(|last| *last >= element) {
                return Err(Malformed::Unordered);
            }
            set.insert(element);
        }
        Ok(set)
    }
}
