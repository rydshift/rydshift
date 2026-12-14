//! The island values the program hands a call side by side, as a slice of them.

use crate::__rydshift_extern_std::mem::ManuallyDrop;
use crate::__rydshift_extern_std::vec::Vec;

use super::Malformed;
use super::island_values::{value, value_mut};

/// How a call is lent island values side by side.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Gathering {
    /// Through a shared slice of a type that holds no cell: nothing changes them.
    Read,
    /// Through a shared slice of a type that may hold a cell, which the call may change.
    Celled,
    /// Through a mutable slice.
    Changed,
}

/// The values at some entries side by side, for a call that takes them as a slice. One is lent
/// where it is. Several are copied, never dropped, and each written back over its value as the
/// gathering is dropped where the call may change it: the program holds several side by side
/// only by value, which it lends as Rust's borrow of the slice lets nothing else reach them.
pub struct Gathered<Value> {
    at: Lending<Value>,
}

enum Lending<Value> {
    One(*mut Value),
    Copies {
        copies: Vec<ManuallyDrop<Value>>,
        /// Where each copy is written back, in order: none where nothing changes them.
        origins: Vec<*mut Value>,
    },
}

impl<Value> Gathered<Value> {
    /// The values at `entries`, lent as `gathering` says.
    ///
    /// # Safety
    ///
    /// `Kind` is the table of the entries' type, nothing else reaches the values while the
    /// gathering lives, nothing the call is lent of them outlives it, and `values_mut` is called
    /// only of one gathered `Changed`.
    pub unsafe fn of<Kind>(
        entries: impl ExactSizeIterator<Item = u64>,
        gathering: Gathering,
    ) -> Result<Gathered<Value>, Malformed> {
        let count = entries.len();
        let mut copies = Vec::with_capacity(count);
        let mut origins = Vec::new();
        for entry in entries {
            // One value of a shared slice is lent where it is, which a cell changes in place.
            let at: *mut Value = match (gathering, count) {
                (Gathering::Read, _) | (Gathering::Celled, 1) => {
                    // SAFETY: as the caller says.
                    let value = unsafe { value::<Kind, Value>(entry)? };
                    std::ptr::from_ref(value).cast_mut()
                }
                (Gathering::Changed | Gathering::Celled, _) => {
                    // SAFETY: as the caller says.
                    std::ptr::from_mut(unsafe { value_mut::<Kind, Value>(entry)? })
                }
            };
            if count == 1 {
                return Ok(Gathered {
                    at: Lending::One(at),
                });
            }
            if gathering != Gathering::Read {
                origins.push(at);
            }
            // SAFETY: the value lives while its entry is in the table, and the copy is never
            // dropped: it is the value again only once written back over it.
            copies.push(ManuallyDrop::new(unsafe { at.read() }));
        }
        Ok(Gathered {
            at: Lending::Copies { copies, origins },
        })
    }

    /// The values, side by side.
    pub fn values(&self) -> &[Value] {
        match &self.at {
            // SAFETY: the value lives while the gathering does, as `of`'s caller says.
            Lending::One(at) => std::slice::from_ref(unsafe { &**at }),
            // SAFETY: a `ManuallyDrop<Value>` is laid out as a `Value`.
            Lending::Copies { copies, .. } => unsafe {
                &*std::ptr::slice_from_raw_parts(copies.as_ptr().cast::<Value>(), copies.len())
            },
        }
    }

    /// The values, side by side, to change.
    pub fn values_mut(&mut self) -> &mut [Value] {
        match &mut self.at {
            // SAFETY: as for `values`, and the value was read to change, as `of`'s caller says.
            Lending::One(at) => std::slice::from_mut(unsafe { &mut **at }),
            // SAFETY: as for `values`.
            Lending::Copies { copies, .. } => unsafe {
                &mut *std::ptr::slice_from_raw_parts_mut(
                    copies.as_mut_ptr().cast::<Value>(),
                    copies.len(),
                )
            },
        }
    }
}

impl<Value> Drop for Gathered<Value> {
    fn drop(&mut self) {
        let Lending::Copies { copies, origins } = &mut self.at else {
            return;
        };
        for (copy, origin) in copies.iter_mut().zip(origins.iter()) {
            // SAFETY: the copy is the value as the call left it, which replaces the one it was
            // made of without dropping it: the two are one value, taken out once here.
            unsafe { origin.write(ManuallyDrop::take(copy)) };
        }
    }
}
