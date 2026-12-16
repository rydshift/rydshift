//! A `OnceCell` or a `OnceLock` crosses as whether it holds a value, then the value. Lent, it is
//! one cell: the program reads a copy of what it holds once it holds one, which never changes
//! while it is lent, and sets it where it holds none (`Act::Set`), keeping its value where it does.

use crate::__rydshift_extern_core::ptr;
use crate::__rydshift_extern_std::cell::OnceCell;
use crate::__rydshift_extern_std::sync::OnceLock;
use crate::__rydshift_extern_std::vec::Vec;

use super::super::lend::{Held, Lent};
use super::super::shared::showing;
use super::acts::{Act, Celled, Guard};
use super::{
    Decode, Encode, Fault, Forget, Give, Input, Loan, Malformed, TooLong, Walker, give, take,
};

/// Writes what a cell that may hold `value` holds: whether it does, then the value.
fn written<Value: Encode>(value: Option<&Value>, output: &mut Vec<u8>) -> Result<(), TooLong> {
    value.is_some().encode(output)?;
    value.map_or(Ok(()), |value| value.encode(output))
}

/// Reads what a cell holds as `written` writes it.
fn read<Value>(
    input: &mut Input<'_>,
    value: impl FnOnce(&mut Input<'_>) -> Result<Value, Malformed>,
) -> Result<Option<Value>, Malformed> {
    if bool::decode(input)? {
        value(input).map(Some)
    } else {
        Ok(None)
    }
}

macro_rules! once {
    ($once:ident, $shared:literal) => {
        impl<Value: Encode + Decode + Give + Forget> Celled for $once<Value> {
            const SHARED: bool = $shared;

            unsafe fn act(
                at: *const (),
                act: Act,
                _guards: &mut Vec<Guard>,
                input: &mut Input<'_>,
                output: &mut Vec<u8>,
            ) -> Result<(), Fault> {
                // SAFETY: the caller says what `at` is.
                let cell = unsafe { &*at.cast::<$once<Value>>() };
                match act {
                    // What it holds is shown, as it is the cell's for good once it holds it.
                    Act::Get => showing(|| written(cell.get(), output))?,
                    Act::Set => {
                        let value = Value::decode(input)?;
                        match cell.set(value) {
                            Ok(()) => true.encode(output)?,
                            // The program keeps its own, which it set nothing with.
                            Err(value) => {
                                value.forget();
                                false.encode(output)?;
                            }
                        }
                    }
                    Act::Leave
                    | Act::Borrow
                    | Act::Retain
                    | Act::Release
                    | Act::Take
                    | Act::Put
                    | Act::Keep
                    | Act::Exchange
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
                let held = unsafe { ptr::read(at.cast::<$once<Value>>()) }.into_inner();
                held.is_some().encode(output)?;
                held.map_or(Ok(()), |value| value.give(output))
            }
        }

        impl<Value: Encode + Decode + Give + Forget> Encode for $once<Value> {
            fn encode(&self, output: &mut Vec<u8>) -> Result<(), TooLong> {
                give(self, output, |output| written(self.get(), output))
            }
        }

        impl<Value: Encode + Decode + Give + Forget> Decode for $once<Value> {
            fn decode(input: &mut Input<'_>) -> Result<Self, Malformed> {
                take(input, |input, loan| {
                    let held = match loan {
                        Loan::Moved => read(input, Value::decode)?,
                        Loan::Lent => input.giving_up(|input| read(input, Value::decode))?,
                    };
                    Ok((held.map_or_else($once::new, $once::from), 0))
                })
            }
        }

        impl<'held, Value: Lent<'held> + Encode + Decode + Give + Forget> Lent<'held>
            for $once<Value>
        {
            fn lend(input: &mut Input<'_>, held: &'held Held) -> Result<Self, Malformed> {
                take(input, |input, _loan| {
                    let value =
                        input.giving_up(|input| read(input, |input| Value::lend(input, held)))?;
                    Ok((value.map_or_else($once::new, $once::from), 0))
                })
            }
        }

        impl<Value: Give> Give for $once<Value> {
            fn give(self, output: &mut Vec<u8>) -> Result<(), TooLong> {
                0_u64.encode(output)?;
                let held = self.into_inner();
                held.is_some().encode(output)?;
                super::referred::celled(|| held.map_or(Ok(()), |value| value.give(output)))
            }
        }

        impl<Value: Forget> Forget for $once<Value> {
            fn forget(self) {
                if super::EMPTIED.get() {
                    crate::__rydshift_extern_core::mem::forget(self);
                } else if let Some(value) = self.into_inner() {
                    value.forget();
                }
            }

            fn walk(&self, walker: &mut Walker) {
                walker.cell(self, |walker| {
                    if let Some(value) = self.get() {
                        walker.visit(value);
                    }
                });
            }
        }
    };
}

once!(OnceCell, false);
once!(OnceLock, true);
