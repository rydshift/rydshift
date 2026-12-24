//! A cell another thread may reach is lent by each call that reads it: the call that wrote it
//! first, and any call of another thread that lends it again while it is here, which asks for a
//! loan of it first (`Act::Loan`) and gives it back as it ends (`Act::Unloan`). It goes home as
//! the last of them ends. Where that is not the first, what the first held of it, the boxes the
//! cell is in, is let go of only then.

use crate::__rydshift_extern_core::{mem, ptr};
use crate::__rydshift_extern_std::boxed::Box;
use crate::__rydshift_extern_std::sync::{Arc, Mutex, PoisonError};
use crate::__rydshift_extern_std::vec::Vec;

use super::{Act, Encode, Numbered, TooLong, emptied, forgotten, referred, with_cells, with_local};

/// What letting go of a holder's values waits for: the cells it sent home ahead of them that
/// another call still reaches.
pub struct Sent(Orphan);

impl Sent {
    /// Lets go of what `body` does now, or once the cells it waits for went home.
    pub fn leave(self, body: impl FnOnce() + 'static) {
        self.0.leave(body);
    }
}

/// Sends home what the cells of `numbers` hold, but those another call still reaches. One that
/// refers to another of them writes it by its number, which it keeps until they have all gone.
pub fn send_home(numbers: Vec<u64>) -> Sent {
    let orphan = Orphan::new();
    super::homeward::together(|| {
        for number in numbers {
            if orphan.waits_for(number) {
                continue;
            }
            let mut written = Vec::new();
            match sent_home(number, &mut written) {
                Ok(()) => with_local(|local| local.news.append(&mut written)),
                Err(TooLong(_)) => unwritten_news(),
            }
        }
    });
    Sent(orphan)
}

/// What a call that is over left to let go of, the boxes of what it was lent, until the loans of
/// its cells by other calls are over.
#[derive(Clone)]
pub(super) struct Orphan(Arc<Mutex<Left>>);

#[derive(Default)]
struct Left {
    /// How many of its cells other calls still reach.
    waiting: usize,
    body: Option<Box<dyn FnOnce() + Send>>,
}

/// What lets go of the boxes, which no other thread reaches: the cells in them are reached only
/// by number, and the last call that does lets go of them.
struct Unsent<Body>(Body);

// SAFETY: as above; the thread that runs it is the last that reached what it lets go of.
unsafe impl<Body> Send for Unsent<Body> {}

impl<Body: FnOnce()> Unsent<Body> {
    fn run(self) {
        (self.0)();
    }
}

impl Orphan {
    pub(super) fn new() -> Self {
        Orphan(Arc::new(Mutex::new(Left::default())))
    }

    fn left<Answer>(&self, body: impl FnOnce(&mut Left) -> Answer) -> Answer {
        // Nothing done under the lock panics halfway.
        body(&mut self.0.lock().unwrap_or_else(PoisonError::into_inner))
    }

    /// Whether another call still reaches cell `number`, which stays here until that is over. One
    /// that none does is leaving from then on, as one step, and no call is granted it anymore.
    pub(super) fn waits_for(&self, number: u64) -> bool {
        with_cells(|cells| {
            let Some(entry) = cells.entries.get_mut(&number) else {
                return false;
            };
            if entry.loans == 0 {
                entry.leaving = true;
                return false;
            }
            self.left(|left| left.waiting = left.waiting.saturating_add(1));
            entry.orphan = Some(self.clone());
            true
        })
    }

    /// Lets go of what `body` does now, or once the last loan of the cells it waits for is over.
    pub(super) fn leave(self, body: impl FnOnce() + 'static) {
        let unsent = Unsent(body);
        let now = self.left(|left| {
            if left.waiting == 0 {
                return Some(unsent);
            }
            left.body = Some(Box::new(move || unsent.run()));
            None
        });
        if let Some(unsent) = now {
            emptied(|| unsent.run());
        }
    }

    /// One cell it waited for went home.
    fn released(self) {
        let body = self.left(|left| {
            left.waiting = left.waiting.saturating_sub(1);
            if left.waiting == 0 {
                left.body.take()
            } else {
                None
            }
        });
        if let Some(body) = body {
            emptied(body);
        }
    }
}

/// Answers a loan of cell `number` or its end, writing whether the cell is lent and, as a loan
/// ends, whether it went home and what it holds: whether `act` was one of those.
pub(super) fn answered(number: u64, act: Act, output: &mut Vec<u8>) -> Result<bool, TooLong> {
    match act {
        Act::Loan => {
            let lent = with_cells(|cells| {
                let entry = cells.entries.get_mut(&number)?;
                if entry.leaving {
                    return None;
                }
                entry.loans = entry.loans.saturating_add(1);
                Some(())
            });
            lent.is_some().encode(output)?;
        }
        Act::Unloan => {
            let ended = with_cells(|cells| {
                let entry = cells.entries.get_mut(&number)?;
                entry.loans = entry.loans.saturating_sub(1);
                let ended = (entry.loans == 0).then(|| entry.orphan.take()).flatten();
                entry.leaving |= ended.is_some();
                Some(ended)
            });
            ended.is_some().encode(output)?;
            let Some(ended) = ended else {
                return Ok(true);
            };
            ended.is_some().encode(output)?;
            if let Some(orphan) = ended {
                // What the call that lent it left goes in the cell's batch: a place it sends
                // home that refers to the cell writes it by its number.
                let sent = super::homeward::together(|| {
                    let sent = sent_home(number, output);
                    orphan.released();
                    sent
                });
                sent?;
            }
        }
        Act::Get
        | Act::Set
        | Act::Leave
        | Act::Borrow
        | Act::Retain
        | Act::Release
        | Act::Take
        | Act::Put
        | Act::Keep
        | Act::Exchange
        | Act::Lock
        | Act::Read
        | Act::Poisoned
        | Act::ClearPoison
        | Act::Where => return Ok(false),
    }
    Ok(true)
}

/// Ends the program where what went home cannot be written among the news: the program would go
/// on with what the island no longer holds, so nothing may unwind past it.
pub(super) fn unwritten_news() -> ! {
    use crate::__rydshift_extern_std::io::Write;
    // A report standard error refuses has nowhere else to go.
    let _unheard = crate::__rydshift_extern_std::io::stderr()
        .write_all(b"rydshift: what a cell holds is too long to go home\n");
    crate::__rydshift_extern_std::process::abort()
}

/// Writes cell `number` and what it holds, which goes home as its loan is over.
pub(super) fn sent_home(number: u64, output: &mut Vec<u8>) -> Result<(), TooLong> {
    let Some(mut entry) = forgotten(number) else {
        return Ok(());
    };
    // Another crate's island keeps it, and sends it home.
    if entry.foreign.is_some() {
        return Ok(());
    }
    let guards = entry.guards(number);
    // What the cell holds still is the program's, and goes on where the program holds it.
    mem::forget(entry.homes);
    let go_home = match entry.numbered {
        Numbered::Cell { go_home, .. } => go_home,
        // The loan is over, so nothing reads the value where it was.
        Numbered::Kept(home) => {
            home.settle();
            return Ok(());
        }
    };
    let Some(at) = entry.at else {
        return Ok(());
    };
    let mut written = Vec::new();
    number.encode(&mut written)?;
    // SAFETY: the cell is where the walk found it, and its loan is over.
    referred::celled(|| unsafe {
        go_home(ptr::with_exposed_provenance(at), guards, &mut written)
    })?;
    output.append(&mut written);
    Ok(())
}
