//! The program's error payloads in the copy of a cell lent while the program borrows it: one the
//! island holds by the program's handle, and one copied as its value. Lent, each stays the
//! program's; once the program's last borrow ends with the cell still lent, the island's copy
//! owns them, as Rust's cell holds the one value.

use crate::__rydshift_extern_std::cell::RefCell;
use crate::__rydshift_extern_std::collections::BTreeMap;
use crate::__rydshift_extern_std::sync::{Mutex, PoisonError};
use crate::__rydshift_extern_std::{thread_local, vec::Vec};

use super::super::{error, io, payload};

/// A payload of the program's in what a cell holds.
#[derive(Clone, Copy)]
pub enum Lent {
    /// The program's, which the island holds by this handle.
    Handle(u64),
    /// A copy at this address, whose value the program lent.
    Copy(usize),
    /// The bits, at this address, of a payload the island keeps for the program.
    Copied(usize),
}

thread_local! {
    /// The payloads of the cells being read, in the order read.
    static NOTED: RefCell<Vec<Lent>> = const { RefCell::new(Vec::new()) };
}

/// The payloads in each cell lent, by its number. A cell another thread reaches is kept there.
static HELD: Mutex<BTreeMap<u64, Vec<Lent>>> = Mutex::new(BTreeMap::new());

fn with_held<Answer>(body: impl FnOnce(&mut BTreeMap<u64, Vec<Lent>>) -> Answer) -> Answer {
    body(&mut HELD.lock().unwrap_or_else(PoisonError::into_inner))
}

/// Notes that the cell being read holds `lent`.
pub fn noted(lent: Lent) {
    NOTED.with_borrow_mut(|noted| noted.push(lent));
}

/// Where a cell's read began among what is noted. A read that fails lets go of what it noted.
pub struct Noting(usize);

impl Noting {
    pub fn begin() -> Self {
        Noting(NOTED.with_borrow(Vec::len))
    }

    /// Holds what was noted since the read began as what cell `number` holds.
    pub fn held_by(self, number: u64) {
        let lent = NOTED.with_borrow_mut(|noted| noted.split_off(self.0.min(noted.len())));
        if !lent.is_empty() {
            with_held(|held| held.insert(number, lent));
        }
    }
}

impl Drop for Noting {
    fn drop(&mut self) {
        NOTED.with_borrow_mut(|noted| noted.truncate(self.0));
    }
}

/// Forgets what cell `number` held, which is gone.
pub fn forgotten(number: u64) {
    with_held(|held| held.remove(&number));
}

/// The island's copy of cell `number`, and of each cell of `inner` it holds, owns from now on
/// the payloads it holds of the program's.
pub fn kept(number: u64, inner: &[u64]) {
    let lent: Vec<Lent> = with_held(|held| {
        [number]
            .iter()
            .chain(inner)
            .filter_map(|cell| held.remove(cell))
            .flatten()
            .collect()
    });
    for held in lent {
        match held {
            Lent::Handle(handle) => error::adopt(handle),
            Lent::Copy(at) => payload::unlent(at),
            Lent::Copied(at) => {
                io::uncopied(at);
            }
        }
    }
}
