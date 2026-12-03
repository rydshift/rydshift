//! A type with no need of its own whose values stay in the island because a method of a trait's
//! impl for it needs the island and cannot be an island function: translated code reaches that
//! method through the trait, by no name a caller could be set aside for. What reads or builds
//! the type's fields then runs in the island too, and the method is an island function that
//! takes the value by its handle.

use std::cell::RefCell;
use std::ops::AddAssign;
use std::rc::Rc;

/// Reads through a raw pointer, which sets the function around it aside.
macro_rules! set_aside {
    () => {
        let value = 0_u8;
        let pointer = &value as *const u8;
        // SAFETY: the pointer is to a local that is alive.
        let _ = unsafe { pointer.read() };
    };
}

/// Shares its entries, which no export can lend as bytes.
pub struct Ledger {
    entries: Rc<RefCell<Vec<u32>>>,
}

impl Ledger {
    pub fn new() -> Ledger {
        Ledger {
            entries: Rc::default(),
        }
    }

    pub fn total(&self) -> u32 {
        self.entries.borrow().iter().sum()
    }

    /// Another ledger that shares these entries.
    pub fn shared(&self) -> Ledger {
        Ledger {
            entries: Rc::clone(&self.entries),
        }
    }
}

impl Default for Ledger {
    fn default() -> Ledger {
        Ledger::new()
    }
}

impl AddAssign<u32> for Ledger {
    fn add_assign(&mut self, value: u32) {
        set_aside!();
        self.entries.borrow_mut().push(value);
    }
}

/// Adds through the trait, as generic code does.
fn added<T: AddAssign<u32>>(target: &mut T, value: u32) {
    *target += value;
}

pub fn main() {
    let mut ledger = Ledger::default();
    ledger += 3;
    added(&mut ledger, 4);
    let mut other = ledger.shared();
    other += 5;
    println!("{} {}", ledger.total(), other.total());
}
