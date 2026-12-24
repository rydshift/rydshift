//! A holder lets go of what it holds once the cells of every holder of its call went home: a cell
//! may hold a borrow of what another parameter lent. A place a moved cell refers to goes home as
//! its holder lets go of it.

use crate::__rydshift_extern_std::boxed::Box;
use crate::__rydshift_extern_std::vec::Vec;

use super::super::cells::{self, Walker};
use super::super::forget::Forget;
use super::super::{Give, TooLong};
use super::{Changed, Changing, Held};

/// How a value a holder keeps ends as the holder lets go of it. A lend that shares an element
/// with another may end the other's copy of a value as its own would: `send` writes the value in
/// the box home under a number, `give` gives it back and `quiet` does neither, each letting go of
/// the box.
#[derive(Clone, Copy)]
pub(super) enum Ending {
    Forgotten,
    /// Given back, as a value lent to change.
    Given {
        send: Sending,
    },
    /// Written among the news under `number`, as the value of a place a moved cell refers to,
    /// read `depth` cells' values deep.
    Home {
        number: u64,
        depth: usize,
        send: Sending,
        give: Changed,
        quiet: unsafe fn(*mut ()),
    },
}

impl Ending {
    /// Whether the value is given back or goes home, rather than only let go of.
    pub(super) fn ends(self) -> bool {
        match self {
            Ending::Given { .. } | Ending::Home { .. } => true,
            Ending::Forgotten => false,
        }
    }
}

pub(super) type Sending = unsafe fn(*mut (), u64);

/// The ending of a value lent to change, in a box of its own.
pub(super) fn given<Value: Give + Forget>() -> Ending {
    Ending::Given {
        send: send_given::<Value>,
    }
}

unsafe fn send_given<Value: Give + Forget>(at: *mut (), number: u64) {
    // SAFETY: `at` is a box of a `Value` a holder let go of, let go of once, here.
    let value = *unsafe { Box::from_raw(at.cast::<Value>()) };
    cells::went_home(number, |output| value.give(output));
}

unsafe fn send_home<Value: Give + Forget>(at: *mut (), number: u64) {
    // SAFETY: `at` is a box of a `Homed<Value>` that `hold_home` let go of, let go of once, here.
    let Homed { value, .. } = *unsafe { Box::from_raw(at.cast::<Homed<Value>>()) };
    cells::went_home(number, |output| value.give(output));
}

unsafe fn give_home<Value: Give + Forget>(
    at: *mut (),
    output: &mut Vec<u8>,
) -> Result<(), TooLong> {
    // SAFETY: as for `send_home`.
    let Homed { value, .. } = *unsafe { Box::from_raw(at.cast::<Homed<Value>>()) };
    value.give(output)
}

unsafe fn quiet_home<Value: Give + Forget>(at: *mut ()) {
    // SAFETY: as for `send_home`.
    let Homed { value, .. } = *unsafe { Box::from_raw(at.cast::<Homed<Value>>()) };
    value.forget();
}

/// A value of a place of the program's a moved cell refers to, which goes home among the news
/// under `number` as the holder lets go of it: the call is over, and the borrow with it.
struct Homed<Value: Give + Forget> {
    number: u64,
    value: Value,
}

impl<Value: Give + Forget> Forget for Homed<Value> {
    fn forget(self) {
        let Homed { number, value } = self;
        cells::went_home(number, |output| value.give(output));
    }

    fn walk(&self, walker: &mut Walker) {
        self.value.walk(walker);
    }
}

impl Held {
    /// Holds `value`, of the place `number` of a moved cell, until it goes home.
    pub(super) fn hold_home<'held, Value: Give + Forget + 'held>(
        &'held self,
        number: u64,
        value: Value,
    ) -> Changing<'held, Value> {
        let ending = Ending::Home {
            number,
            depth: cells::referred::depth(),
            send: send_home::<Value>,
            give: give_home::<Value>,
            quiet: quiet_home::<Value>,
        };
        let at = self.place(Homed { number, value }, None, ending);
        // SAFETY: `at` is the box `place` just made, which lives until the holder drops.
        Changing::placed(unsafe { &raw mut (*at).value })
    }
}

/// Sends home the cells of each holder of a call as it drops, which it does before the holders,
/// declared before it, in the order they were read: together, as a cell may refer to one another
/// parameter lent. Each holder, all of which end with the call, then lets go of what it holds in
/// the same batch, the last read first, so a place a moved cell refers to that refers to a cell
/// the call lent writes that cell by its number.
pub struct Homes<'held, const COUNT: usize>(pub [&'held Held; COUNT]);

impl<const COUNT: usize> Drop for Homes<'_, COUNT> {
    fn drop(&mut self) {
        cells::homeward::together(|| {
            for held in self.0 {
                let numbers = held.cells.take();
                if !numbers.is_empty() {
                    held.sent.replace(Some(cells::send_home(numbers)));
                }
            }
            for held in self.0.iter().rev() {
                held.let_go();
            }
        });
    }
}

impl Held {
    /// Lets go of what the holder holds, now or once the cells it sent home ahead of it that
    /// another call still reaches went home (`cells/loans.rs`).
    fn let_go(&self) {
        let places = self.places.take();
        // What borrows goes before what it borrows, which was read first.
        let body = move || {
            for place in places.into_iter().rev() {
                // SAFETY: the box is one `place` let go of, which nothing else lets go of.
                unsafe { (place.forget)(place.at) };
            }
        };
        match self.sent.take() {
            Some(sent) => sent.leave(body),
            None => cells::over(self.cells.take(), body),
        }
    }
}

impl Drop for Held {
    fn drop(&mut self) {
        // What `Homes` let go of already leaves nothing here.
        self.let_go();
    }
}
