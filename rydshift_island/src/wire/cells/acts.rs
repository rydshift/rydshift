//! What the program asks of a cell it reaches by number, and what each kind of cell answers.

use crate::__rydshift_extern_std::{boxed::Box, vec::Vec};

use super::{Decode, Fault, Input, Malformed, TooLong};

/// What the program asks of a cell whose value the island has.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Act {
    /// A `Cell`'s value, moved out of it until one is set, or copied where it is `Copy`.
    Get,
    /// A value in place of the one moved out.
    Set,
    /// The value put back by a program that leaked the mutable borrow, which is never over.
    Leave,
    /// A shared borrow, and what it reads.
    Borrow,
    /// One more shared borrow of what is borrowed already.
    Retain,
    Release,
    /// The mutable borrow, and the value moved out for as long as it is borrowed.
    Take,
    /// The value put back, and the mutable borrow let go of.
    Put,
    /// What the cell holds is the cell's own from now on, whose borrows by the program are over.
    Keep,
    /// An atomic's value replaced where it is the one the program read, and what it was.
    Exchange,
    /// A lock's exclusive borrow, waited for, and the value moved out while it lasts.
    Lock,
    /// A lock's shared borrow, waited for, and what it reads.
    Read,
    /// Whether a lock is poisoned.
    Poisoned,
    ClearPoison,
    /// One more call reaches a cell another thread may reach, which stays here until it is over.
    Loan,
    /// That call is over, and the cell goes home where it was the last.
    Unloan,
    /// Where the cell is, and the values it is the first cell of, by type, for another crate's
    /// island it is lent to while it is here (`cells/foreign.rs`).
    Where,
}

impl Decode for Act {
    fn decode(input: &mut Input<'_>) -> Result<Self, Malformed> {
        Ok(match u8::decode(input)? {
            0 => Act::Get,
            1 => Act::Set,
            2 => Act::Leave,
            3 => Act::Borrow,
            4 => Act::Retain,
            5 => Act::Release,
            6 => Act::Take,
            7 => Act::Put,
            8 => Act::Keep,
            9 => Act::Exchange,
            10 => Act::Lock,
            11 => Act::Read,
            12 => Act::Poisoned,
            13 => Act::ClearPoison,
            14 => Act::Loan,
            15 => Act::Unloan,
            16 => Act::Where,
            _ => return Err(Malformed::Cell),
        })
    }
}

/// A borrow of a `RefCell` the program holds, in a box of its own.
pub struct Guard {
    pub(super) at: *mut (),
    release: unsafe fn(*mut ()),
}

impl Guard {
    pub(super) fn new<Borrowing>(borrowing: Borrowing) -> Self {
        unsafe fn release<Borrowing>(at: *mut ()) {
            // SAFETY: `at` is the box `new` let go of, taken back once.
            drop(unsafe { Box::from_raw(at.cast::<Borrowing>()) });
        }
        Guard {
            at: Box::into_raw(Box::new(borrowing)).cast(),
            release: release::<Borrowing>,
        }
    }
}

impl Drop for Guard {
    fn drop(&mut self) {
        // SAFETY: the box is the guard's own, let go of once.
        unsafe { (self.release)(self.at) };
    }
}

/// A cell the program reaches by its number, of a type its entry does not name.
pub trait Celled: Sized {
    /// Whether another thread may reach the cell, whose borrows are each that thread's own.
    const SHARED: bool = false;

    /// Does what the program asks, with what it wrote, and writes the answer.
    ///
    /// # Safety
    ///
    /// `at` is a cell of this type where it stays, and `guards` the program's borrows of it.
    unsafe fn act(
        at: *const (),
        act: Act,
        guards: &mut Vec<Guard>,
        input: &mut Input<'_>,
        output: &mut Vec<u8>,
    ) -> Result<(), Fault>;

    /// The borrows of a `RefCell` the program held as it lent it: how many shared ones, or -1 for
    /// the mutable one.
    ///
    /// # Safety
    ///
    /// As for `act`.
    unsafe fn borrowed(at: *const (), borrows: i32) -> Vec<Guard>;

    /// Writes what the cell holds, moved out of it: the cell holds nothing from then on. The
    /// program's borrows of it are its own from then on too.
    ///
    /// # Safety
    ///
    /// As for `act`.
    unsafe fn go_home(
        at: *const (),
        guards: Vec<Guard>,
        output: &mut Vec<u8>,
    ) -> Result<(), TooLong>;
}
