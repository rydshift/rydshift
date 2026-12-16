//! Values the island keeps that may change through a shared reference, numbered by the host's
//! address of them as cells are, which go back home with what the function left of them.

use crate::__rydshift_extern_core::mem;
use crate::__rydshift_extern_std::convert::TryFrom;

use super::super::handle::{self, Address, Placed};
use super::super::homes::Home;
use super::{Entry, ISLAND_NUMBER, KEPT_NUMBER, Numbered, type_of, with_cells, with_local};

/// The value the host holds at `address`, as its bits, which may change where what holds it is
/// until it goes back home.
///
/// # Safety
///
/// As for `handle::copied`.
pub(in super::super) unsafe fn read_kept<Value>(address: Address) -> Value {
    // SAFETY: the caller's promise; a value lent already is where its entry says.
    let (home, value) = unsafe {
        (
            Home::of(Placed::<Value>::at(address)),
            handle::copied(address),
        )
    };
    let number = wide(address.0) | KEPT_NUMBER;
    with_cells(|cells| match cells.entries.get(&number) {
        Some(_) => mem::forget(home),
        None => {
            let entry = Entry::new::<Value>(None, Numbered::Kept(home));
            cells.entries.insert(number, entry);
        }
    });
    with_local(|local| local.read.push(number));
    value
}

fn wide(address: usize) -> u64 {
    u64::try_from(address).unwrap_or(u64::MAX)
}

/// The address the host holds the value of `Value`'s type at `at` by, where it is not home.
pub(in super::super) fn home_at<Value: ?Sized>(at: usize) -> Option<usize> {
    with_cells(|cells| {
        if cells.numbers.is_empty() {
            return None;
        }
        let number = cells.numbers.get(&(at, type_of::<Value>()))?;
        usize::try_from(number ^ KEPT_NUMBER)
            .ok()
            .filter(|_| number & KEPT_NUMBER != 0 && number & ISLAND_NUMBER == 0)
    })
}
