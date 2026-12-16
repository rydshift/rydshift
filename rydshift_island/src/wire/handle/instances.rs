//! The values of a type generic over what it holds that the host holds by handles: each instance
//! of it lays out and drops its values as its own, so each value given records how its instance
//! drops and copies one, which the type's one drop export and one copy export go through.

use crate::__rydshift_extern_core::ptr::Pointee;
use crate::__rydshift_extern_std::boxed::Box;
use crate::__rydshift_extern_std::collections::BTreeMap;
use crate::__rydshift_extern_std::io::Write;
use crate::__rydshift_extern_std::ptr;
use crate::__rydshift_extern_std::sync::{Mutex, PoisonError};

use super::{Address, Extent, Placed, borrow, give, give_boxed, release_placed};

/// How a value of one instance is dropped, by its address and its pointer's metadata, and
/// copied, by its address.
#[derive(Clone, Copy)]
struct Instance {
    release: unsafe fn(usize, usize),
    copy: unsafe fn(Address) -> Address,
}

/// The instance of each value the host holds by its address, of such a type. A record outlives a
/// value the island takes back, until another value is given at its address.
static INSTANCES: Mutex<BTreeMap<usize, Instance>> = Mutex::new(BTreeMap::new());

fn record(address: usize, instance: Instance) {
    // A map changed only by whole insertions and removals is whole where a holder panicked.
    INSTANCES
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .insert(address, instance);
}

/// Moves `value` into a box of its own, as [`give`] does, and records how its instance drops and
/// copies it.
pub fn give_instanced<Value>(value: Value) -> Address {
    let address = give(value);
    record(
        address.0,
        Instance {
            release: release_sized::<Value>,
            copy: copy_bits::<Value>,
        },
    );
    address
}

/// Where the value in `value` is, in a box the host holds, as [`give_boxed`] says, recording how
/// its instance drops it. A value only a pointer knows the size of is never copied.
pub fn give_boxed_instanced<Value: ?Sized>(value: Box<Value>) -> Placed<Value>
where
    <Value as Pointee>::Metadata: Extent,
{
    let placed = give_boxed(value);
    record(
        placed.address.0,
        Instance {
            release: release_unsized::<Value>,
            copy: uncopied,
        },
    );
    placed
}

/// # Safety
///
/// As for [`release_placed`], of a sized `Value` at `address`.
unsafe fn release_sized<Value>(address: usize, _extent: usize) {
    // SAFETY: as the caller promises.
    unsafe { release_placed(Placed::<Value>::at(Address(address))) }
}

/// # Safety
///
/// As for [`release_placed`], of the `Value` at `address` whose pointer's metadata `extent` is
/// the word of.
unsafe fn release_unsized<Value: ?Sized>(address: usize, extent: usize)
where
    <Value as Pointee>::Metadata: Extent,
{
    // SAFETY: as the caller promises.
    unsafe { release_placed(Placed::<Value>::of_words(address, extent)) }
}

/// A copy of the value at `address`, its bits in a box of their own.
///
/// # Safety
///
/// `address` holds a value of a `Copy` instance: Rust copies a value of no other.
unsafe fn copy_bits<Value>(address: Address) -> Address {
    // SAFETY: the value is `Copy`, so its bits are a value of its own.
    give_instanced(unsafe { ptr::read(borrow::<Value>(address)) })
}

/// What no copy of a value only a pointer knows the size of reaches: Rust copies none.
unsafe fn uncopied(_address: Address) -> Address {
    unheard(b"rydshift: a copy of a value only a pointer knows the size of\n")
}

/// Writes `message` where a panic would be written and aborts: what follows would read a value
/// the island does not have, so nothing may unwind past it.
fn unheard(message: &[u8]) -> ! {
    let _unheard = crate::__rydshift_extern_std::io::stderr().write_all(message);
    crate::__rydshift_extern_std::process::abort()
}

/// The instance the value at `address` was given as, which no longer holds it once `taken`.
fn instance(address: usize, taken: bool) -> Instance {
    let mut instances = INSTANCES.lock().unwrap_or_else(PoisonError::into_inner);
    let found = if taken {
        instances.remove(&address)
    } else {
        instances.get(&address).copied()
    };
    drop(instances);
    found.unwrap_or_else(|| unheard(b"rydshift: a handle of no value the island gave\n"))
}

/// Drops the value at `address`, with the word `extent` of its pointer's metadata where it has
/// any, which the host held and holds no more.
///
/// # Safety
///
/// `address` was given by [`give_instanced`] or [`give_boxed_instanced`] with the metadata
/// `extent` is the word of, and is not handed back again.
pub unsafe fn release_instanced(address: usize, extent: usize) {
    // SAFETY: the record is of the instance the value was given as.
    unsafe { (instance(address, true).release)(address, extent) }
}

/// A copy of the value at `address` in a box of its own.
///
/// # Safety
///
/// `address` was given by [`give_instanced`] for a value of a `Copy` instance.
pub unsafe fn copy_instanced(address: Address) -> Address {
    // SAFETY: as the caller promises.
    unsafe { (instance(address.0, false).copy)(address) }
}
