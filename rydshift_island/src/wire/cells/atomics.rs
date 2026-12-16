//! An atomic crosses as a cell of its value. Lent, it is one cell another thread may reach: the
//! program reads and stores its value in the island, and changes it by replacing the value it read
//! where that is still the one there, as many times as it takes (`Act::Exchange`).

use crate::__rydshift_extern_core::ptr;
use crate::__rydshift_extern_core::sync::atomic::{
    AtomicBool, AtomicI8, AtomicI16, AtomicI32, AtomicI64, AtomicIsize, AtomicU8, AtomicU16,
    AtomicU32, AtomicU64, AtomicUsize, Ordering,
};
#[cfg(target_has_atomic = "128")]
use crate::__rydshift_extern_core::sync::atomic::{AtomicI128, AtomicU128};
use crate::__rydshift_extern_std::vec::Vec;

use super::super::lend::{Held, Lent};
use super::acts::{Act, Celled, Guard};
use super::{
    Decode, Encode, Fault, Forget, Give, Input, Loan, Malformed, TooLong, Walker, give, take,
};

macro_rules! atomics {
    ($($(#[$target:meta])? $atomic:ty => $value:ty),*) => {$(
        $(#[$target])?
        impl Celled for $atomic {
            const SHARED: bool = true;

            unsafe fn act(
                at: *const (),
                act: Act,
                _guards: &mut Vec<Guard>,
                input: &mut Input<'_>,
                output: &mut Vec<u8>,
            ) -> Result<(), Fault> {
                // SAFETY: the caller says what `at` is.
                let atomic = unsafe { &*at.cast::<$atomic>() };
                match act {
                    Act::Get => atomic.load(Ordering::SeqCst).encode(output)?,
                    Act::Set => atomic.store(<$value>::decode(input)?, Ordering::SeqCst),
                    Act::Exchange => {
                        let current = <$value>::decode(input)?;
                        let replacement = <$value>::decode(input)?;
                        let exchanged = atomic.compare_exchange(
                            current,
                            replacement,
                            Ordering::SeqCst,
                            Ordering::SeqCst,
                        );
                        exchanged.is_ok().encode(output)?;
                        exchanged.unwrap_or_else(|actual| actual).encode(output)?;
                    }
                    Act::Leave
                    | Act::Borrow
                    | Act::Retain
                    | Act::Release
                    | Act::Take
                    | Act::Put
                    | Act::Keep
                    | Act::Lock
                    | Act::Read
                    | Act::Poisoned
                    | Act::ClearPoison
                    | Act::Loan
                    | Act::Unloan
            | Act::Where => return Err(Malformed::Cell.into()),
                }
                Ok(())
            }

            unsafe fn borrowed(_at: *const (), _borrows: i32) -> Vec<Guard> {
                Vec::new()
            }

            unsafe fn go_home(
                at: *const (),
                _guards: Vec<Guard>,
                output: &mut Vec<u8>,
            ) -> Result<(), TooLong> {
                // SAFETY: the caller says what `at` is, and reads nothing of it again.
                unsafe { ptr::read(at.cast::<$atomic>()) }.into_inner().encode(output)
            }
        }

        $(#[$target])?
        impl Encode for $atomic {
            fn encode(&self, output: &mut Vec<u8>) -> Result<(), TooLong> {
                give(self, output, |output| self.load(Ordering::SeqCst).encode(output))
            }
        }

        $(#[$target])?
        impl Decode for $atomic {
            fn decode(input: &mut Input<'_>) -> Result<Self, Malformed> {
                take(input, |input, loan| {
                    let value = match loan {
                        Loan::Moved => <$value>::decode(input)?,
                        Loan::Lent => input.giving_up(<$value>::decode)?,
                    };
                    Ok((<$atomic>::new(value), 0))
                })
            }
        }

        $(#[$target])?
        impl<'held> Lent<'held> for $atomic {
            fn lend(input: &mut Input<'_>, _held: &'held Held) -> Result<Self, Malformed> {
                Self::decode(input)
            }
        }

        $(#[$target])?
        impl Give for $atomic {
            fn give(self, output: &mut Vec<u8>) -> Result<(), TooLong> {
                0_u64.encode(output)?;
                self.into_inner().encode(output)
            }
        }

        $(#[$target])?
        impl Forget for $atomic {
            fn forget(self) {}

            fn walk(&self, walker: &mut Walker) {
                walker.cell(self, |_| {});
            }
        }
    )*};
}

atomics!(
    AtomicBool => bool,
    AtomicI8 => i8,
    AtomicI16 => i16,
    AtomicI32 => i32,
    AtomicI64 => i64,
    AtomicIsize => isize,
    AtomicU8 => u8,
    AtomicU16 => u16,
    AtomicU32 => u32,
    AtomicU64 => u64,
    AtomicUsize => usize,
    #[cfg(target_has_atomic = "128")]
    AtomicI128 => i128,
    #[cfg(target_has_atomic = "128")]
    AtomicU128 => u128
);
