//! What the program asks of each kind of cell, and how each is read, written and let go of.

use crate::__rydshift_extern_core::mem::{self, ManuallyDrop, MaybeUninit};
use crate::__rydshift_extern_core::ptr;
use crate::__rydshift_extern_std::cell::{Cell, Ref, RefCell, RefMut};
use crate::__rydshift_extern_std::vec::Vec;

use super::super::lend::{Held, Lent};
use super::super::shared::showing;
use super::acts::{Act, Celled, Guard};
use super::{
    Decode, EMPTIED, Encode, Fault, Forget, Give, Input, Loan, Malformed, TooLong, Walker, emptied,
    give, take,
};

impl<Value: Encode + Decode + Give> Celled for Cell<Value> {
    unsafe fn act(
        at: *const (),
        act: Act,
        _guards: &mut Vec<Guard>,
        input: &mut Input<'_>,
        output: &mut Vec<u8>,
    ) -> Result<(), Fault> {
        // SAFETY: the caller says what `at` is.
        let held = unsafe { &*at.cast::<Cell<Value>>() }.as_ptr();
        match act {
            // SAFETY: the value is `Copy`, or is moved out until `Set` writes another in its
            // place, which the program does before anything else reads the cell.
            Act::Get => unsafe { ptr::read(held) }.give(output)?,
            Act::Set => {
                let value = Value::decode(input)?;
                // SAFETY: as for `Get`: what is written over was moved out.
                unsafe { ptr::write(held, value) };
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
            | Act::Where => {
                return Err(Malformed::Cell.into());
            }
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
        unsafe { ptr::read(at.cast::<Cell<Value>>()) }
            .into_inner()
            .give(output)
    }
}

/// How a `RefCell` is borrowed, as both sides write it.
fn state<Value>(cell: &RefCell<Value>) -> i8 {
    if cell.try_borrow_mut().is_ok() {
        0
    } else if cell.try_borrow().is_ok() {
        1
    } else {
        -1
    }
}

/// A cell of `value` borrowed as `state` says, by a guard that is never dropped.
fn borrowed<Value>(value: Value, state: i8) -> Result<RefCell<Value>, Malformed> {
    let cell = RefCell::new(value);
    match state {
        0 => {}
        1 => mem::forget(cell.borrow()),
        -1 => mem::forget(cell.borrow_mut()),
        _ => return Err(Malformed::Cell),
    }
    Ok(cell)
}

/// A cell the program borrowed mutably as it lent it, which holds nothing until it puts the value
/// back: until then nothing reads it.
fn taken_out<Value>() -> RefCell<Value> {
    let cell = RefCell::new(MaybeUninit::<Value>::zeroed());
    // SAFETY: a `MaybeUninit<Value>` is laid out as a `Value`, which nothing reads of the cell
    // before the guard made of it writes one.
    unsafe { mem::transmute_copy(&ManuallyDrop::new(cell)) }
}

/// Reads a `RefCell` with how the program borrows it: one that moves by guards never dropped, and
/// one lent by guards the program holds, with the value only where it is not taken out.
fn read<Value>(
    input: &mut Input<'_>,
    loan: Loan,
    value: impl FnOnce(&mut Input<'_>) -> Result<Value, Malformed>,
) -> Result<(RefCell<Value>, i32), Malformed> {
    match loan {
        Loan::Moved => {
            let state = i8::decode(input)?;
            Ok((borrowed(value(input)?, state)?, 0))
        }
        Loan::Lent => {
            let borrows = i32::decode(input)?;
            let cell = match borrows {
                ..0 => taken_out(),
                0 => RefCell::new(input.giving_up(value)?),
                1.. => RefCell::new(input.borrowing(value)?),
            };
            Ok((cell, borrows))
        }
    }
}

impl<Value: Encode + Decode + Give + Forget> Celled for RefCell<Value> {
    unsafe fn act(
        at: *const (),
        act: Act,
        guards: &mut Vec<Guard>,
        input: &mut Input<'_>,
        output: &mut Vec<u8>,
    ) -> Result<(), Fault> {
        // SAFETY: the caller says what `at` is.
        let cell = unsafe { &*at.cast::<RefCell<Value>>() };
        match act {
            Act::Borrow => match cell.try_borrow() {
                Ok(guard) => {
                    true.encode(output)?;
                    showing(|| (*guard).encode(output))?;
                    guards.push(Guard::new::<Ref<'_, Value>>(guard));
                }
                Err(_) => false.encode(output)?,
            },
            Act::Retain => {
                let guard = cell.try_borrow().map_err(|_| Malformed::Cell)?;
                guards.push(Guard::new::<Ref<'_, Value>>(guard));
            }
            Act::Release => drop(guards.pop().ok_or(Malformed::Cell)?),
            Act::Take => match cell.try_borrow_mut() {
                Ok(guard) => {
                    true.encode(output)?;
                    // SAFETY: the value is moved out until `Put` writes another in its place,
                    // and nothing reads it before, as the cell is borrowed until then.
                    unsafe { ptr::read(&raw const *guard) }.give(output)?;
                    guards.push(Guard::new::<RefMut<'_, Value>>(guard));
                }
                Err(_) => false.encode(output)?,
            },
            Act::Put | Act::Leave => {
                let value = Value::decode(input)?;
                let guard = guards.pop().ok_or(Malformed::Cell)?;
                // SAFETY: the one guard of a cell borrowed mutably is the `RefMut` that `Take`
                // boxed, and what is written over was moved out.
                unsafe {
                    let borrowed = &mut *guard.at.cast::<RefMut<'_, Value>>();
                    ptr::write(&raw mut **borrowed, value);
                }
                if act == Act::Leave {
                    mem::forget(guard);
                }
            }
            // What is done of the cells in it is done of their numbers.
            Act::Keep => {}
            Act::Get
            | Act::Set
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

    unsafe fn borrowed(at: *const (), borrows: i32) -> Vec<Guard> {
        // SAFETY: the caller says what `at` is.
        let cell = unsafe { &*at.cast::<RefCell<Value>>() };
        if borrows < 0 {
            let guard = cell.try_borrow_mut().ok();
            return guard
                .map(Guard::new::<RefMut<'_, Value>>)
                .into_iter()
                .collect();
        }
        let guards = (0..borrows).filter_map(|_| cell.try_borrow().ok());
        guards.map(Guard::new::<Ref<'_, Value>>).collect()
    }

    unsafe fn go_home(
        at: *const (),
        guards: Vec<Guard>,
        output: &mut Vec<u8>,
    ) -> Result<(), TooLong> {
        // SAFETY: the caller says what `at` is, and reads nothing of it again.
        let cell = unsafe { &*at.cast::<RefCell<Value>>() };
        // The program has the value of a cell it borrows still: it took it out to change it, or
        // reads its own.
        let is_borrowed = !guards.is_empty();
        let is_shared = cell.try_borrow().is_ok();
        drop(guards);
        state(cell).encode(output)?;
        (!is_borrowed).encode(output)?;
        if is_borrowed && !is_shared {
            return Ok(());
        }
        // SAFETY: the value is moved out once, as nothing reads the cell again.
        let value = unsafe { ptr::read(cell.as_ptr()) };
        if is_borrowed {
            // Its cells went home by their own numbers.
            emptied(|| value.forget());
            return Ok(());
        }
        value.give(output)
    }
}

impl<Value: Encode + Decode + Give> Encode for Cell<Value> {
    fn encode(&self, output: &mut Vec<u8>) -> Result<(), TooLong> {
        give(self, output, |output| {
            // SAFETY: nothing changes the cell while its value is written.
            unsafe { &*self.as_ptr() }.encode(output)
        })
    }
}

impl<Value: Encode + Decode + Give + Forget> Encode for RefCell<Value> {
    fn encode(&self, output: &mut Vec<u8>) -> Result<(), TooLong> {
        give(self, output, |output| {
            state(self).encode(output)?;
            // SAFETY: nothing changes the cell while its value is written.
            unsafe { &*self.as_ptr() }.encode(output)
        })
    }
}

impl<Value: Encode + Decode + Give> Decode for Cell<Value> {
    fn decode(input: &mut Input<'_>) -> Result<Self, Malformed> {
        take(input, |input, loan| {
            let value = match loan {
                Loan::Moved => Value::decode(input)?,
                Loan::Lent => input.giving_up(Value::decode)?,
            };
            Ok((Cell::new(value), 0))
        })
    }
}

impl<Value: Encode + Decode + Give + Forget> Decode for RefCell<Value> {
    fn decode(input: &mut Input<'_>) -> Result<Self, Malformed> {
        take(input, |input, loan| read(input, loan, Value::decode))
    }
}

impl<'held, Value: Lent<'held> + Encode + Decode + Give> Lent<'held> for Cell<Value> {
    fn lend(input: &mut Input<'_>, held: &'held Held) -> Result<Self, Malformed> {
        take(input, |input, _loan| {
            let value = input.giving_up(|input| Value::lend(input, held))?;
            Ok((Cell::new(value), 0))
        })
    }
}

impl<'held, Value: Lent<'held> + Encode + Decode + Give + Forget> Lent<'held> for RefCell<Value> {
    fn lend(input: &mut Input<'_>, held: &'held Held) -> Result<Self, Malformed> {
        take(input, |input, loan| {
            read(input, loan, |input| Value::lend(input, held))
        })
    }
}

impl<Value: Give> Give for Cell<Value> {
    fn give(self, output: &mut Vec<u8>) -> Result<(), TooLong> {
        0_u64.encode(output)?;
        // What it holds is written as a cell's, a mutable reference by the place it refers to.
        super::referred::celled(|| self.into_inner().give(output))
    }
}

impl<Value: Give> Give for RefCell<Value> {
    fn give(self, output: &mut Vec<u8>) -> Result<(), TooLong> {
        0_u64.encode(output)?;
        state(&self).encode(output)?;
        super::referred::celled(|| self.into_inner().give(output))
    }
}

/// What a cell holds that went home, or is in the cell its bits were read of, stays there.
impl<Value: Forget> Forget for Cell<Value> {
    fn forget(self) {
        if EMPTIED.get() {
            mem::forget(self);
        } else {
            self.into_inner().forget();
        }
    }

    fn walk(&self, walker: &mut Walker) {
        walker.cell(self, |_| {});
    }
}

impl<Value: Forget> Forget for RefCell<Value> {
    fn forget(self) {
        if EMPTIED.get() {
            mem::forget(self);
        } else {
            self.into_inner().forget();
        }
    }

    fn walk(&self, walker: &mut Walker) {
        walker.cell(self, |walker| {
            // SAFETY: the program borrows the cell, so nothing changes what it holds meanwhile.
            walker.visit(unsafe { &*self.as_ptr() });
        });
    }
}
