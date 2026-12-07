//! `cmp::Ordering`: the number of its variant, in the order Rust declares them.

use crate::__rydshift_extern_std::cmp::Ordering;
use crate::__rydshift_extern_std::vec::Vec;

use super::{Decode, Encode, Input, Malformed, TooLong, decode_variant, encode_variant};

impl Encode for Ordering {
    fn encode(&self, output: &mut Vec<u8>) -> Result<(), TooLong> {
        let variant = match self {
            Ordering::Less => 0,
            Ordering::Equal => 1,
            Ordering::Greater => 2,
        };
        encode_variant(variant, output)
    }
}

impl Decode for Ordering {
    fn decode(input: &mut Input<'_>) -> Result<Self, Malformed> {
        match decode_variant(input)? {
            0 => Ok(Ordering::Less),
            1 => Ok(Ordering::Equal),
            2 => Ok(Ordering::Greater),
            index => Err(Malformed::Variant(index)),
        }
    }
}
