//! What an island reads of what the host wrote, and how the host hands over the values the island
//! keeps in it.

use crate::__rydshift_extern_core::mem;
use crate::__rydshift_extern_std::convert::{TryFrom, TryInto};

use super::allocations::Placement;
use super::{Decode, Malformed};

/// The bytes a call was handed, read from the front.
pub struct Input<'bytes> {
    pub(super) bytes: &'bytes [u8],
    handing: Handing,
}

/// How the host hands over the values the island keeps in what is read.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Handing {
    /// Given up: each is moved out of where it is kept.
    Taken,
    /// Lent for the call: each is read as its bits, and stays where it is kept.
    Lent,
    /// Lent for a call that may answer with a reference to it: its bits stand for it by where it
    /// is kept.
    Answered,
    /// Lent in a cell the program borrows, which keeps what it holds once the borrow is over.
    Borrowed,
    /// In an allocation the program and the island share, which the island drops where it lets
    /// go of the last reference.
    Shared,
}

impl<'bytes> Input<'bytes> {
    pub fn new(bytes: &'bytes [u8]) -> Self {
        Input {
            bytes,
            handing: Handing::Taken,
        }
    }

    /// What another crate's codec left of a call's bytes, or leaves another's, read on as they
    /// were handed over, which `handed` numbers.
    pub fn continued(bytes: &'bytes [u8], handed: u8) -> Self {
        let handing = match handed {
            1 => Handing::Lent,
            2 => Handing::Borrowed,
            3 => Handing::Shared,
            4 => Handing::Answered,
            _ => Handing::Taken,
        };
        Input { bytes, handing }
    }

    /// The number of how what is read is handed over, for `continued`.
    pub fn handed(&self) -> u8 {
        match self.handing {
            Handing::Taken => 0,
            Handing::Lent => 1,
            Handing::Borrowed => 2,
            Handing::Shared => 3,
            Handing::Answered => 4,
        }
    }

    /// Whether the host gives up the values the island keeps in what is being read.
    pub fn gives_up(&self) -> bool {
        self.handing == Handing::Taken
    }

    pub fn handing(&self) -> Handing {
        self.handing
    }

    fn handing_over<Value>(
        &mut self,
        handing: Handing,
        read: impl FnOnce(&mut Self) -> Result<Value, Malformed>,
    ) -> Result<Value, Malformed> {
        let outer = mem::replace(&mut self.handing, handing);
        let value = read(self);
        self.handing = outer;
        value
    }

    /// What `read` reads of a value the host gives up, the values the island keeps in it among
    /// it.
    pub fn giving_up<Value>(
        &mut self,
        read: impl FnOnce(&mut Self) -> Result<Value, Malformed>,
    ) -> Result<Value, Malformed> {
        self.handing_over(Handing::Taken, read)
    }

    /// What `read` reads of a value the host goes on holding: the values the island keeps in it
    /// stay where they are.
    pub fn lending<Value>(
        &mut self,
        read: impl FnOnce(&mut Self) -> Result<Value, Malformed>,
    ) -> Result<Value, Malformed> {
        self.handing_over(Handing::Lent, read)
    }

    /// The same, of what the call may answer with a reference to.
    pub fn answering<Value>(
        &mut self,
        read: impl FnOnce(&mut Self) -> Result<Value, Malformed>,
    ) -> Result<Value, Malformed> {
        self.handing_over(Handing::Answered, read)
    }

    /// What `read` reads of what a cell the program borrows holds.
    pub fn borrowing<Value>(
        &mut self,
        read: impl FnOnce(&mut Self) -> Result<Value, Malformed>,
    ) -> Result<Value, Malformed> {
        let handing = match self.handing {
            Handing::Shared => Handing::Shared,
            Handing::Taken | Handing::Lent | Handing::Answered | Handing::Borrowed => {
                Handing::Borrowed
            }
        };
        self.handing_over(handing, read)
    }

    /// What `read` reads of a value the program and the island share from now on.
    pub fn sharing<Value>(
        &mut self,
        read: impl FnOnce(&mut Self) -> Result<Value, Malformed>,
    ) -> Result<Value, Malformed> {
        self.handing_over(Handing::Shared, read)
    }

    /// What is left to read, which a linked crate's codec reads on from.
    pub fn rest(&self) -> &'bytes [u8] {
        self.bytes
    }

    pub(super) fn take(&mut self, length: usize) -> Result<&'bytes [u8], Malformed> {
        let (taken, rest) = self
            .bytes
            .split_at_checked(length)
            .ok_or(Malformed::Truncated)?;
        self.bytes = rest;
        Ok(taken)
    }

    pub(super) fn array<const LENGTH: usize>(&mut self) -> Result<[u8; LENGTH], Malformed> {
        self.take(LENGTH)?
            .try_into()
            .map_err(|_| Malformed::Truncated)
    }

    pub(super) fn length(&mut self) -> Result<usize, Malformed> {
        usize::try_from(u32::decode(self)?).map_err(|_| Malformed::Truncated)
    }

    /// How many elements of a vector or a slice follow, and where in the program's allocation they
    /// are, where the length says that follows it (`lend/runs.rs`).
    pub(super) fn run_length(&mut self) -> Result<RunLength, Malformed> {
        let length = u32::decode(self)?;
        let placement = if length & PLACED_RUN == 0 {
            None
        } else {
            super::allocations::read_placement(self)?
        };
        let length = usize::try_from(length & !PLACED_RUN).map_err(|_| Malformed::Truncated)?;
        Ok(RunLength { length, placement })
    }

    /// That every byte was read: a call is handed its arguments and nothing more.
    pub fn finish(self) -> Result<(), Malformed> {
        match self.bytes.len() {
            0 => Ok(()),
            left => Err(Malformed::Trailing(left)),
        }
    }
}

/// The bit of a run's length that says where the run is follows it, past any length a program
/// writes.
pub(super) const PLACED_RUN: u32 = 1 << 31;

/// The length of a run of elements, and the program's allocation they are in and the element of
/// it they start at, where the program placed them.
pub(super) struct RunLength {
    pub(super) length: usize,
    pub(super) placement: Option<Placement>,
}
