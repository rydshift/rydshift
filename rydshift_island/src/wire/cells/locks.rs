//! A `Mutex` or a `RwLock` crosses as how it is held, whether it is poisoned, then its value. One
//! that moves is held only by guards that were leaked, so a lock read held stays so. Lent, it is
//! one cell another thread may reach: the program locks it in the island, waiting where another
//! holds it, has the value for as long as it holds the lock, and puts it back as it lets go, which
//! poisons the lock where the program was panicking (`Act::Put`).

use crate::__rydshift_extern_core::mem::{self, MaybeUninit};
use crate::__rydshift_extern_core::ptr;
use crate::__rydshift_extern_std::boxed::Box;
use crate::__rydshift_extern_std::panic::{self, AssertUnwindSafe};
use crate::__rydshift_extern_std::sync::{
    LockResult, Mutex, MutexGuard, RwLock, RwLockReadGuard, RwLockWriteGuard, TryLockError,
};
use crate::__rydshift_extern_std::vec::Vec;

use super::super::lend::{Held, Lent};
use super::super::shared::showing;
use super::acts::{Act, Celled, Guard};
use super::{
    Decode, Encode, Fault, Forget, Give, Input, Loan, Malformed, TooLong, Walker, give, take,
};

/// Lets go of `guard` as a guard dropped while its thread panics does, which poisons its lock.
fn poisoning(guard: Guard) {
    if cfg!(panic = "unwind") {
        // The unwind is this one's own, which nothing else sees: no hook runs for it.
        let _ = panic::catch_unwind(AssertUnwindSafe(move || {
            let _held = guard;
            panic::resume_unwind(Box::new(()));
        }));
    }
}

/// The guard a lock gave, and whether it was poisoned.
fn guarded<Locked>(result: LockResult<Locked>) -> (Locked, bool) {
    match result {
        Ok(guard) => (guard, false),
        Err(poisoned) => (poisoned.into_inner(), true),
    }
}

/// The guard a lock gave without waiting, and whether it was poisoned; none where another holds it.
fn tried<Locked>(result: Result<Locked, TryLockError<Locked>>) -> Option<(Locked, bool)> {
    match result {
        Ok(guard) => Some((guard, false)),
        Err(TryLockError::Poisoned(poisoned)) => Some((poisoned.into_inner(), true)),
        Err(TryLockError::WouldBlock) => None,
    }
}

/// Writes the value an exclusive guard holds, moved out of it until it is put back, and keeps it.
///
/// # Safety
///
/// `value` is the place the guard holds, which nothing reads before `put` writes another there.
unsafe fn moved_out<Value: Give, Locked>(
    (guard, poisoned): (Locked, bool),
    value: *const Value,
    guards: &mut Vec<Guard>,
    output: &mut Vec<u8>,
) -> Result<(), TooLong> {
    poisoned.encode(output)?;
    // SAFETY: the caller's promise.
    unsafe { ptr::read(value) }.give(output)?;
    guards.push(Guard::new::<Locked>(guard));
    Ok(())
}

/// Puts back the value the program had while it held the lock, and lets go of the guard as it
/// says: as it was, poisoning the lock, or never.
///
/// # Safety
///
/// The last of `guards` is an exclusive guard of a lock of `Value` whose value was moved out.
unsafe fn put<Value: Decode, Locked>(
    act: Act,
    guards: &mut Vec<Guard>,
    input: &mut Input<'_>,
    place: impl FnOnce(&mut Locked) -> *mut Value,
) -> Result<(), Fault> {
    let value = Value::decode(input)?;
    let poisons = act == Act::Put && bool::decode(input)?;
    let guard = guards.pop().ok_or(Malformed::Cell)?;
    // SAFETY: the caller's promise; what is written over was moved out.
    unsafe { ptr::write(place(&mut *guard.at.cast::<Locked>()), value) };
    match (act, poisons) {
        (Act::Leave, _) => mem::forget(guard),
        (_, true) => poisoning(guard),
        (_, false) => drop(guard),
    }
    Ok(())
}

impl<Value: Encode + Decode + Give + Forget> Celled for Mutex<Value> {
    const SHARED: bool = true;

    unsafe fn act(
        at: *const (),
        act: Act,
        guards: &mut Vec<Guard>,
        input: &mut Input<'_>,
        output: &mut Vec<u8>,
    ) -> Result<(), Fault> {
        // SAFETY: the caller says what `at` is.
        let lock = unsafe { &*at.cast::<Mutex<Value>>() };
        let value = lock.data_ptr().cast_const();
        match act {
            Act::Take => match tried(lock.try_lock()) {
                Some(locked) => {
                    true.encode(output)?;
                    // SAFETY: the guard keeps the value from others until it is put back.
                    unsafe { moved_out(locked, value, guards, output) }?;
                }
                None => false.encode(output)?,
            },
            // SAFETY: as for `Take`, the guard keeps the value from everyone else.
            Act::Lock => unsafe { moved_out(guarded(lock.lock()), value, guards, output) }?,
            // SAFETY: the program's guard is the last, as only one holds the lock.
            Act::Put | Act::Leave => unsafe {
                put::<Value, MutexGuard<'_, Value>>(act, guards, input, |guard| &raw mut **guard)
            }?,
            Act::Poisoned => lock.is_poisoned().encode(output)?,
            Act::ClearPoison => lock.clear_poison(),
            Act::Get
            | Act::Set
            | Act::Borrow
            | Act::Retain
            | Act::Release
            | Act::Keep
            | Act::Exchange
            | Act::Read
            | Act::Loan
            | Act::Unloan
            | Act::Where => return Err(Malformed::Cell.into()),
        }
        Ok(())
    }

    unsafe fn borrowed(at: *const (), borrows: i32) -> Vec<Guard> {
        // SAFETY: the caller says what `at` is.
        let lock = unsafe { &*at.cast::<Mutex<Value>>() };
        let held = (borrows < 0).then(|| tried(lock.try_lock())).flatten();
        held.map(|(guard, _)| Guard::new::<MutexGuard<'_, Value>>(guard))
            .into_iter()
            .collect()
    }

    unsafe fn go_home(
        at: *const (),
        guards: Vec<Guard>,
        output: &mut Vec<u8>,
    ) -> Result<(), TooLong> {
        // SAFETY: the caller says what `at` is, and reads nothing of it again.
        let lock = unsafe { &*at.cast::<Mutex<Value>>() };
        // The program has the value of a lock it holds still: it moved it out.
        let is_held = !guards.is_empty();
        drop(guards);
        let leaked = tried(lock.try_lock())
            .map(|(guard, _)| drop(guard))
            .is_none();
        leaked.encode(output)?;
        lock.is_poisoned().encode(output)?;
        (!is_held).encode(output)?;
        if is_held {
            return Ok(());
        }
        // SAFETY: the value is moved out once, as nothing reads the lock again.
        unsafe { ptr::read(lock.data_ptr()) }.give(output)
    }
}

impl<Value: Encode + Decode + Give + Forget> Celled for RwLock<Value> {
    const SHARED: bool = true;

    unsafe fn act(
        at: *const (),
        act: Act,
        guards: &mut Vec<Guard>,
        input: &mut Input<'_>,
        output: &mut Vec<u8>,
    ) -> Result<(), Fault> {
        // SAFETY: the caller says what `at` is.
        let lock = unsafe { &*at.cast::<RwLock<Value>>() };
        let value = lock.data_ptr().cast_const();
        let read = |(guard, poisoned): (RwLockReadGuard<'_, Value>, bool),
                    guards: &mut Vec<Guard>,
                    output: &mut Vec<u8>|
         -> Result<(), TooLong> {
            poisoned.encode(output)?;
            showing(|| (*guard).encode(output))?;
            guards.push(Guard::new::<RwLockReadGuard<'_, Value>>(guard));
            Ok(())
        };
        match act {
            Act::Borrow => match tried(lock.try_read()) {
                Some(reading) => {
                    true.encode(output)?;
                    read(reading, guards, output)?;
                }
                None => false.encode(output)?,
            },
            Act::Read => read(guarded(lock.read()), guards, output)?,
            Act::Retain => {
                let (guard, _) = guarded(lock.read());
                guards.push(Guard::new::<RwLockReadGuard<'_, Value>>(guard));
            }
            Act::Release => drop(guards.pop().ok_or(Malformed::Cell)?),
            Act::Take => match tried(lock.try_write()) {
                Some(written) => {
                    true.encode(output)?;
                    // SAFETY: the write guard keeps the value from others until it is put back.
                    unsafe { moved_out(written, value, guards, output) }?;
                }
                None => false.encode(output)?,
            },
            // SAFETY: as for `Take`, the write guard keeps the value from everyone else.
            Act::Lock => unsafe { moved_out(guarded(lock.write()), value, guards, output) }?,
            // SAFETY: the program's write guard is the last, as no other borrow lasts beside it.
            Act::Put | Act::Leave => unsafe {
                put::<Value, RwLockWriteGuard<'_, Value>>(act, guards, input, |guard| {
                    &raw mut **guard
                })
            }?,
            Act::Poisoned => lock.is_poisoned().encode(output)?,
            Act::ClearPoison => lock.clear_poison(),
            // What is done of the cells in it is done of their numbers.
            Act::Keep => {}
            Act::Get | Act::Set | Act::Exchange | Act::Loan | Act::Unloan | Act::Where => {
                return Err(Malformed::Cell.into());
            }
        }
        Ok(())
    }

    unsafe fn borrowed(at: *const (), borrows: i32) -> Vec<Guard> {
        // SAFETY: the caller says what `at` is.
        let lock = unsafe { &*at.cast::<RwLock<Value>>() };
        if borrows < 0 {
            let held = tried(lock.try_write());
            return held
                .map(|(guard, _)| Guard::new::<RwLockWriteGuard<'_, Value>>(guard))
                .into_iter()
                .collect();
        }
        let guards = (0..borrows).filter_map(|_| tried(lock.try_read()));
        guards
            .map(|(guard, _)| Guard::new::<RwLockReadGuard<'_, Value>>(guard))
            .collect()
    }

    unsafe fn go_home(
        at: *const (),
        guards: Vec<Guard>,
        output: &mut Vec<u8>,
    ) -> Result<(), TooLong> {
        // SAFETY: the caller says what `at` is, and reads nothing of it again.
        let lock = unsafe { &*at.cast::<RwLock<Value>>() };
        let is_borrowed = !guards.is_empty();
        let is_read = tried(lock.try_read())
            .map(|(guard, _)| drop(guard))
            .is_some();
        drop(guards);
        state(lock).encode(output)?;
        lock.is_poisoned().encode(output)?;
        (!is_borrowed).encode(output)?;
        // The program's write guard has the value, which it moved out.
        if is_borrowed && !is_read {
            return Ok(());
        }
        // SAFETY: the value is moved out once, as nothing reads the lock again.
        let value = unsafe { ptr::read(lock.data_ptr()) };
        if is_borrowed {
            // Its cells went home by their own numbers.
            super::emptied(|| value.forget());
            return Ok(());
        }
        value.give(output)
    }
}

/// How a `RwLock` that moves is held, by guards that were leaked: read (1), written (-1) or not.
fn state<Value>(lock: &RwLock<Value>) -> i8 {
    if tried(lock.try_write()).is_some() {
        0
    } else if tried(lock.try_read()).is_some() {
        1
    } else {
        -1
    }
}

/// Poisons `lock` where `poisoned`, and holds it as `state` says by guards never dropped.
fn left_as<Lock>(
    lock: Lock,
    poisoned: bool,
    exclusive: impl Fn(&Lock) -> Guard,
    shared: impl Fn(&Lock) -> Option<Guard>,
    state: i8,
) -> Result<Lock, Malformed> {
    if poisoned {
        poisoning(exclusive(&lock));
    }
    match state {
        0 => {}
        1 => mem::forget(shared(&lock).ok_or(Malformed::Cell)?),
        -1 => mem::forget(exclusive(&lock)),
        _ => return Err(Malformed::Cell),
    }
    Ok(lock)
}

fn mutex<Value>(value: Value, locked: bool, poisoned: bool) -> Result<Mutex<Value>, Malformed> {
    left_as(
        Mutex::new(value),
        poisoned,
        |lock| Guard::new::<MutexGuard<'_, Value>>(guarded(lock.lock()).0),
        |_| None,
        if locked { -1 } else { 0 },
    )
}

fn rw_lock<Value>(value: Value, state: i8, poisoned: bool) -> Result<RwLock<Value>, Malformed> {
    left_as(
        RwLock::new(value),
        poisoned,
        |lock| Guard::new::<RwLockWriteGuard<'_, Value>>(guarded(lock.write()).0),
        |lock| {
            Some(Guard::new::<RwLockReadGuard<'_, Value>>(
                guarded(lock.read()).0,
            ))
        },
        state,
    )
}

/// Reads a lock the program lends: how it holds it, then the value where it does not hold it
/// exclusively, lent as it is where it reads it. One the program holds exclusively holds nothing
/// here until the program puts its value back, and nothing reads it until then.
fn lent_lock<Lock, Value>(
    input: &mut Input<'_>,
    value: impl FnOnce(&mut Input<'_>) -> Result<Value, Malformed>,
    made: impl FnOnce(Value, bool) -> Result<Lock, Malformed>,
    taken_out: impl FnOnce(bool) -> Result<Lock, Malformed>,
) -> Result<(Lock, i32), Malformed> {
    let borrows = i32::decode(input)?;
    let poisoned = bool::decode(input)?;
    let lock = match borrows {
        0 => made(input.giving_up(value)?, poisoned)?,
        1.. => made(input.borrowing(value)?, poisoned)?,
        ..0 => taken_out(poisoned)?,
    };
    Ok((lock, borrows))
}

/// A lock of `Value` made of one of `MaybeUninit<Value>` by `made`, which holds nothing yet.
fn taken_out<Value, Uninit>(made: Uninit) -> Value {
    // SAFETY: a lock of `MaybeUninit<Value>` is laid out as one of `Value`, which nothing reads
    // before the guard made of it writes one.
    unsafe { mem::transmute_copy(&mem::ManuallyDrop::new(made)) }
}

impl<Value: Encode + Decode + Give + Forget> Encode for Mutex<Value> {
    fn encode(&self, output: &mut Vec<u8>) -> Result<(), TooLong> {
        give(self, output, |output| {
            let locked = tried(self.try_lock())
                .map(|(guard, _)| drop(guard))
                .is_none();
            locked.encode(output)?;
            self.is_poisoned().encode(output)?;
            // SAFETY: nothing changes the lock's value while it is written: no guard but a
            // leaked one holds it.
            unsafe { &*self.data_ptr() }.encode(output)
        })
    }
}

impl<Value: Encode + Decode + Give + Forget> Encode for RwLock<Value> {
    fn encode(&self, output: &mut Vec<u8>) -> Result<(), TooLong> {
        give(self, output, |output| {
            state(self).encode(output)?;
            self.is_poisoned().encode(output)?;
            // SAFETY: as for a `Mutex`.
            unsafe { &*self.data_ptr() }.encode(output)
        })
    }
}

impl<Value: Encode + Decode + Give + Forget> Decode for Mutex<Value> {
    fn decode(input: &mut Input<'_>) -> Result<Self, Malformed> {
        take(input, |input, loan| match loan {
            Loan::Moved => {
                let locked = bool::decode(input)?;
                let poisoned = bool::decode(input)?;
                Ok((mutex(Value::decode(input)?, locked, poisoned)?, 0))
            }
            Loan::Lent => lent_lock(
                input,
                Value::decode,
                |value, poisoned| mutex(value, false, poisoned),
                |poisoned| mutex_taken_out(poisoned),
            ),
        })
    }
}

impl<Value: Encode + Decode + Give + Forget> Decode for RwLock<Value> {
    fn decode(input: &mut Input<'_>) -> Result<Self, Malformed> {
        take(input, |input, loan| match loan {
            Loan::Moved => {
                let state = i8::decode(input)?;
                let poisoned = bool::decode(input)?;
                Ok((rw_lock(Value::decode(input)?, state, poisoned)?, 0))
            }
            Loan::Lent => lent_lock(
                input,
                Value::decode,
                |value, poisoned| rw_lock(value, 0, poisoned),
                |poisoned| rw_lock_taken_out(poisoned),
            ),
        })
    }
}

fn mutex_taken_out<Value>(poisoned: bool) -> Result<Mutex<Value>, Malformed> {
    let lock = mutex(MaybeUninit::<Value>::zeroed(), false, poisoned)?;
    Ok(taken_out(lock))
}

fn rw_lock_taken_out<Value>(poisoned: bool) -> Result<RwLock<Value>, Malformed> {
    let lock = rw_lock(MaybeUninit::<Value>::zeroed(), 0, poisoned)?;
    Ok(taken_out(lock))
}

macro_rules! lent_locks {
    ($($lock:ident => $made:ident, $taken_out:ident),*) => {$(
        impl<'held, Value: Lent<'held> + Encode + Decode + Give + Forget> Lent<'held>
            for $lock<Value>
        {
            fn lend(input: &mut Input<'_>, held: &'held Held) -> Result<Self, Malformed> {
                take(input, |input, _loan| {
                    lent_lock(
                        input,
                        |input| Value::lend(input, held),
                        |value, poisoned| $made(value, Default::default(), poisoned),
                        $taken_out,
                    )
                })
            }
        }

        impl<Value: Forget> Forget for $lock<Value> {
            fn forget(self) {
                if super::EMPTIED.get() {
                    mem::forget(self);
                } else {
                    // A poisoned lock still holds its value, which is the program's.
                    self.into_inner().unwrap_or_else(|poisoned| poisoned.into_inner()).forget();
                }
            }

            fn walk(&self, walker: &mut Walker) {
                walker.cell(self, |walker| {
                    // SAFETY: the program holds the lock or none does, so nothing changes what
                    // it holds meanwhile.
                    walker.visit(unsafe { &*self.data_ptr() });
                });
            }
        }
    )*};
}

lent_locks!(Mutex => mutex, mutex_taken_out, RwLock => rw_lock, rw_lock_taken_out);

impl<Value: Give> Give for Mutex<Value> {
    fn give(self, output: &mut Vec<u8>) -> Result<(), TooLong> {
        0_u64.encode(output)?;
        let locked = tried(self.try_lock())
            .map(|(guard, _)| drop(guard))
            .is_none();
        locked.encode(output)?;
        self.is_poisoned().encode(output)?;
        let held = self
            .into_inner()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        super::referred::celled(|| held.give(output))
    }
}

impl<Value: Give> Give for RwLock<Value> {
    fn give(self, output: &mut Vec<u8>) -> Result<(), TooLong> {
        0_u64.encode(output)?;
        state(&self).encode(output)?;
        self.is_poisoned().encode(output)?;
        let held = self
            .into_inner()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        super::referred::celled(|| held.give(output))
    }
}
