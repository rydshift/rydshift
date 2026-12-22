//! An island value the program puts in an allocation it shares, an `Rc` or an `Arc` it made, which
//! a method of the value takes as its receiver (`self: Rc<Self>`): the island moves the value out of
//! the table into its copy of the allocation, which the method takes as an allocation of the
//! value's own type, its counts the allocation's. The program's entry names the value there until
//! the program lets go of its last strong reference, which moves the value back into the table.

use crate::__rydshift_extern_core::mem::{self, ManuallyDrop};
use crate::__rydshift_extern_core::ptr;
use crate::__rydshift_extern_std::any::type_name;
use crate::__rydshift_extern_std::cell::RefCell;
use crate::__rydshift_extern_std::collections::BTreeMap;
use crate::__rydshift_extern_std::rc::{self, Rc};
use crate::__rydshift_extern_std::sync::{self, Arc};
use crate::__rydshift_extern_std::{boxed::Box, vec::Vec};

use super::super::held::{Held as Shared, Parted};
use super::super::{Decode, Encode, Input, Malformed, TooLong};
use super::{Held, Registered, VALUES, found, free_lent, free_owned};

/// A value of the island's, of whatever type, in an allocation the program made.
pub trait Valued {
    /// The name of the value's type, which the method it is handed to checks it against.
    fn name(&self) -> &'static str;
}

impl<Value> Valued for Value {
    fn name(&self) -> &'static str {
        type_name::<Value>()
    }
}

/// How an entry moves a value of its type into an allocation and back.
#[derive(Clone, Copy)]
pub(super) struct Housing {
    /// Moves the value out of the box the entry owns, which it frees.
    out: unsafe fn(*mut ()) -> Box<dyn Valued>,
    /// Names the value where an allocation holds it.
    point: unsafe fn(*mut (), *const ()),
    /// Moves the value an allocation holds into a box the entry owns.
    own: unsafe fn(*mut (), *const ()),
    free_owned: unsafe fn(*mut ()),
    free_lent: unsafe fn(*mut ()),
}

impl Housing {
    pub(super) fn of<Kind, Value>() -> Housing {
        Housing {
            out: moved_out::<Kind, Value>,
            point: pointed::<Kind, Value>,
            own: owned::<Kind, Value>,
            free_owned: free_owned::<Kind, Value>,
            free_lent: free_lent::<Kind, Value>,
        }
    }
}

unsafe fn moved_out<Kind, Value>(at: *mut ()) -> Box<dyn Valued> {
    // SAFETY: `at` is of `Registered<Kind, Value>`, whose value is in the box the entry owns,
    // moved out of once here.
    let value = unsafe { Box::from_raw((*at.cast::<Registered<Kind, Value>>()).value) };
    erased(value)
}

/// `value` as a value of any type, whatever it borrows: the table holds each value by its address
/// whatever it borrows, and drops it before what it borrows ends (`kept.rs`).
fn erased<'value, Value: 'value>(value: Box<Value>) -> Box<dyn Valued> {
    let held: Box<dyn Valued + 'value> = value;
    // SAFETY: the two differ in the lifetime alone, which the table keeps as above.
    unsafe { mem::transmute::<Box<dyn Valued + 'value>, Box<dyn Valued>>(held) }
}

unsafe fn pointed<Kind, Value>(at: *mut (), value: *const ()) {
    // SAFETY: `at` is of `Registered<Kind, Value>`, and `value` where a `Value` is.
    unsafe { (*at.cast::<Registered<Kind, Value>>()).value = value.cast::<Value>().cast_mut() };
}

unsafe fn owned<Kind, Value>(at: *mut (), value: *const ()) {
    // SAFETY: `value` is where a `Value` is in an allocation that frees it without dropping it,
    // read out once here.
    let moved = unsafe { ptr::read(value.cast::<Value>()) };
    // SAFETY: as for `pointed`.
    unsafe { (*at.cast::<Registered<Kind, Value>>()).value = Box::into_raw(Box::new(moved)) };
}

std::thread_local! {
    /// The entry of each value an allocation holds, by where it is.
    static HOUSED: RefCell<BTreeMap<usize, u64>> = const { RefCell::new(BTreeMap::new()) };
}

fn address(at: *const ()) -> usize {
    at.addr()
}

/// Moves the value at `entry` out of the table, for the allocation the program put it in.
fn house(entry: u64) -> Result<Box<dyn Valued>, Malformed> {
    VALUES.with_borrow_mut(|values| {
        let found = values
            .entries
            .get_mut(&entry)
            .filter(|found| matches!(found.held, Held::Owned | Held::Copied))
            .ok_or(Malformed::IslandValue)?;
        let housing = found.housing.ok_or(Malformed::IslandValue)?;
        found.held = Held::Housed;
        found.free = housing.free_lent;
        // SAFETY: the entry owns the box its value is in, which it no longer frees.
        Ok(unsafe { (housing.out)(found.at) })
    })
}

/// Names the value of `entry` where the allocation holds it, at `at`.
fn placed(entry: u64, at: *const ()) {
    VALUES.with_borrow_mut(|values| {
        let found = values.entries.get_mut(&entry);
        let housed = found.and_then(|found| found.housing.map(|housing| (found, housing)));
        if let Some((found, housing)) = housed {
            // SAFETY: the entry is of the type `housing` was made for, whose value is at `at`.
            unsafe { (housing.point)(found.at, at) };
        }
    });
    HOUSED.with_borrow_mut(|housed| housed.insert(address(at), entry));
}

/// Moves the value of the allocation at `at` back into the table, at the entry the program holds
/// it by: that entry, where there is one.
fn unhoused(at: *const ()) -> Option<u64> {
    let entry = HOUSED.with_borrow_mut(|housed| housed.remove(&address(at)))?;
    VALUES.with_borrow_mut(|values| {
        let found = values
            .entries
            .get_mut(&entry)
            .filter(|found| found.held == Held::Housed)?;
        let housing = found.housing?;
        // SAFETY: the entry is of the type `housing` was made for, whose value is at `at`, which
        // the allocation frees without dropping it.
        unsafe { (housing.own)(found.at, at) };
        found.held = if found.copy.is_some() {
            Held::Copied
        } else {
            Held::Owned
        };
        found.free = housing.free_owned;
        Some(entry)
    })
}

macro_rules! housed {
    ($($module:ident $pointer:ident $new:ident $reserve:ident $fill:ident $let_go:ident $dead:ident;)*) => {$(
        fn $new(read: (Box<dyn Valued>, u64)) -> $pointer<dyn Valued> {
            let (value, entry) = read;
            let made: $pointer<dyn Valued> = $pointer::from(value);
            placed(entry, $pointer::as_ptr(&made).cast());
            made
        }

        fn $reserve(_input: &Input<'_>) -> Option<*const Self> {
            None
        }

        unsafe fn $fill(_at: *const Self, read: (Box<dyn Valued>, u64)) -> $pointer<dyn Valued> {
            Self::$new(read)
        }

        /// The last strong reference the program lets go of hands the value back to the table,
        /// as the program keeps its copy, the entry.
        fn $let_go(held: $pointer<dyn Valued>, parted: Parted<'_>) -> Result<bool, TooLong> {
            if $pointer::strong_count(&held) > 1 {
                drop(held);
                return Ok(false);
            }
            let at: *const () = $pointer::as_ptr(&held).cast();
            let entry = unhoused(at);
            if entry.is_some() {
                let emptied = $pointer::into_raw(held) as *const ManuallyDrop<dyn Valued>;
                // SAFETY: the value was moved out of the allocation, which is freed without
                // dropping it again.
                drop(unsafe { $pointer::from_raw(emptied) });
            } else {
                drop(held);
            }
            if let Parted::Given(output) = parted {
                entry.unwrap_or_default().encode(output)?;
            }
            Ok(true)
        }

        fn $dead(_extent: usize) -> $module::Weak<dyn Valued> {
            let made: $pointer<()> = $pointer::new(());
            let dead: $module::Weak<()> = $pointer::downgrade(&made);
            dead
        }
    )*};
}

/// An allocation the program made of an island value, which the island's copy holds as the value.
impl Shared for dyn Valued {
    type Read = (Box<dyn Valued>, u64);

    fn read(input: &mut Input<'_>) -> Result<Self::Read, Malformed> {
        let entry = u64::decode(input)?;
        Ok((house(entry)?, entry))
    }

    fn write(&self, output: &mut Vec<u8>) -> Result<(), TooLong> {
        let at: *const () = ptr::from_ref(self).cast();
        let entry = HOUSED.with_borrow(|housed| housed.get(&address(at)).copied());
        entry.unwrap_or_default().encode(output)
    }

    fn place(&self, _numbers: Vec<u64>) {}

    housed! {
        rc Rc rc reserve_rc fill_rc let_go_rc dead_rc;
        sync Arc arc reserve_arc fill_arc let_go_arc dead_arc;
    }
}

macro_rules! as_own {
    ($($pointer:ident $housed:ident;)*) => {$(
        /// The allocation `held` as one of `Value`, the type of the island value it holds, which
        /// the entry it is housed at names, of the table `Kind`.
        pub fn $housed<Kind, Value: ?Sized>(
            held: $pointer<dyn Valued>,
        ) -> Result<$pointer<Value>, Malformed> {
            let at: *const () = $pointer::as_ptr(&held).cast();
            let entry = HOUSED
                .with_borrow(|housed| housed.get(&address(at)).copied())
                .ok_or(Malformed::IslandValue)?;
            let registered = found::<Value>(entry, &[Held::Housed])?;
            // SAFETY: the name says the entry is a `Registered<Kind, Value>`, which names the
            // value where the allocation holds it (`placed`).
            let value = unsafe { (*registered.cast::<Registered<Kind, Value>>()).value };
            if value.cast::<()>().cast_const() != at {
                return Err(Malformed::IslandValue);
            }
            let _moved = $pointer::into_raw(held);
            // SAFETY: `value` is where the allocation `held` was of holds the value, whose strong
            // reference `held` was, given over here.
            Ok(unsafe { $pointer::from_raw(value.cast_const()) })
        }
    )*};
}

as_own! {
    Rc housed_rc;
    Arc housed_arc;
}
