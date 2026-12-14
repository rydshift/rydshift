//! The values of the machine and what holds none: a number is its bytes, a `bool` one byte, 0
//! or 1, a `char` its scalar as a `u32`, a `NonZero` the integer's bytes, never all zero,
//! `()` and a `PhantomData` no bytes, and `!` and `Infallible` have no value to cross.

use crate::__rydshift_extern_std::num::NonZero;
use crate::__rydshift_extern_std::vec::Vec;

use super::lend::{Held, Lent};
use super::{Decode, Encode, Forget, Give, Input, Malformed, TooLong};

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

macro_rules! never_zero {
    ($($integer:ty),*) => {$(
        impl Encode for NonZero<$integer> {
            fn encode(&self, output: &mut Vec<u8>) -> Result<(), TooLong> {
                self.get().encode(output)
            }
        }

        impl Decode for NonZero<$integer> {
            fn decode(input: &mut Input<'_>) -> Result<Self, Malformed> {
                NonZero::new(<$integer>::decode(input)?).ok_or(Malformed::Zero)
            }
        }

        impl Give for NonZero<$integer> {
            fn give(self, output: &mut Vec<u8>) -> Result<(), TooLong> {
                self.encode(output)
            }
        }

        impl Forget for NonZero<$integer> {
            fn forget(self) {}
        }

        impl<'held> Lent<'held> for NonZero<$integer> {
            fn lend(input: &mut Input<'_>, _held: &'held Held) -> Result<Self, Malformed> {
                Self::decode(input)
            }
        }
    )*};
}

never_zero!(
    i8, i16, i32, i64, i128, isize, u8, u16, u32, u64, u128, usize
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

/// A marker holds no value of the type it names: no bytes.
impl<Marked: ?Sized> Encode for std::marker::PhantomData<Marked> {
    fn encode(&self, _output: &mut Vec<u8>) -> Result<(), TooLong> {
        Ok(())
    }
}

impl<Marked: ?Sized> Decode for std::marker::PhantomData<Marked> {
    fn decode(_input: &mut Input<'_>) -> Result<Self, Malformed> {
        Ok(std::marker::PhantomData)
    }
}

// `!`, which `Infallible` is, has no values: nothing is ever written of one, and bytes that say
// they hold one are no message.
impl Encode for ! {
    fn encode(&self, _output: &mut Vec<u8>) -> Result<(), TooLong> {
        *self
    }
}

impl Give for ! {
    fn give(self, _output: &mut Vec<u8>) -> Result<(), TooLong> {
        self
    }
}

impl Decode for ! {
    fn decode(_input: &mut Input<'_>) -> Result<Self, Malformed> {
        Err(Malformed::Absent)
    }
}

impl Forget for ! {
    fn forget(self) {
        self
    }
}
