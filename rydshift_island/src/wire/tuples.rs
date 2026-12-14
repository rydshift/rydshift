//! A tuple, whose fields cross in order. The compiler writes after these the tuples of more
//! fields than they have that the crate's values hold.

use crate::__rydshift_extern_std::vec::Vec;

use super::cells::Walker;
use super::forget::Forget;
use super::lend::{Held, Lent};
use super::{Decode, Encode, Give, Input, Malformed, TooLong};

macro_rules! tuples {
    ($(($($field:ident $name:ident $index:tt),+))*) => {$(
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

        impl<$($field: Give),+> Give for ($($field,)+) {
            fn give(self, output: &mut Vec<u8>) -> Result<(), TooLong> {
                let ($($name,)+) = self;
                $($name.give(output)?;)+
                Ok(())
            }
        }

        impl<$($field: Forget),+> Forget for ($($field,)+) {
            fn forget(self) {
                let ($($name,)+) = self;
                $($name.forget();)+
            }

            fn walk(&self, walker: &mut Walker) {
                $(walker.visit(&self.$index);)+
            }
        }

        impl<'held, $($field: Lent<'held>),+> Lent<'held> for ($($field,)+) {
            fn lend(input: &mut Input<'_>, held: &'held Held) -> Result<Self, Malformed> {
                Ok(($($field::lend(input, held)?,)+))
            }
        }
    )*};
}

tuples! {
    (First first 0)
    (First first 0, Second second 1)
    (First first 0, Second second 1, Third third 2)
    (First first 0, Second second 1, Third third 2, Fourth fourth 3)
    (First first 0, Second second 1, Third third 2, Fourth fourth 3, Fifth fifth 4)
    (First first 0, Second second 1, Third third 2, Fourth fourth 3, Fifth fifth 4, Sixth sixth 5)
    (First first 0, Second second 1, Third third 2, Fourth fourth 3, Fifth fifth 4, Sixth sixth 5, Seventh seventh 6)
    (First first 0, Second second 1, Third third 2, Fourth fourth 3, Fifth fifth 4, Sixth sixth 5, Seventh seventh 6, Eighth eighth 7)
}
