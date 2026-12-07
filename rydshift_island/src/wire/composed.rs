//! Options, results, `ControlFlow`, borrows, `Cow` and tuples: values made of others, written as
//! those are.

use crate::__rydshift_extern_std::ops::ControlFlow;
use crate::__rydshift_extern_std::{borrow::ToOwned, vec::Vec};

use super::{Decode, Encode, Input, Malformed, TooLong, encode_variant};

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

/// A `ControlFlow` in the order of its variants: what continues, then what breaks.
impl<Broken: Encode, Continued: Encode> Encode for ControlFlow<Broken, Continued> {
    fn encode(&self, output: &mut Vec<u8>) -> Result<(), TooLong> {
        match self {
            ControlFlow::Continue(value) => {
                0_u8.encode(output)?;
                value.encode(output)
            }
            ControlFlow::Break(value) => {
                1_u8.encode(output)?;
                value.encode(output)
            }
        }
    }
}

impl<Broken: Decode, Continued: Decode> Decode for ControlFlow<Broken, Continued> {
    fn decode(input: &mut Input<'_>) -> Result<Self, Malformed> {
        match u8::decode(input)? {
            0 => Continued::decode(input).map(ControlFlow::Continue),
            1 => Broken::decode(input).map(ControlFlow::Break),
            byte => Err(Malformed::Tag(byte)),
        }
    }
}

/// What a shared reference refers to is shown: the island keeps holding it.
impl<Value: Encode + ?Sized> Encode for &Value {
    fn encode(&self, output: &mut Vec<u8>) -> Result<(), TooLong> {
        super::shared::showing(|| (**self).encode(output))
    }
}

impl<Value: Encode + ?Sized> Encode for &mut Value {
    fn encode(&self, output: &mut Vec<u8>) -> Result<(), TooLong> {
        (**self).encode(output)
    }
}

/// A `Cow` is which it is, borrowed or owned, then what it borrows or owns. It is given back
/// and never read: the island has nothing to borrow for one it would read.
impl<Borrowed: Encode + ToOwned + ?Sized> Encode for std::borrow::Cow<'_, Borrowed>
where
    Borrowed::Owned: Encode,
{
    fn encode(&self, output: &mut Vec<u8>) -> Result<(), TooLong> {
        match self {
            std::borrow::Cow::Borrowed(borrowed) => {
                encode_variant(0, output)?;
                borrowed.encode(output)
            }
            std::borrow::Cow::Owned(owned) => {
                encode_variant(1, output)?;
                owned.encode(output)
            }
        }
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
