//! Text crosses after a byte that says whether it is in an allocation the island keeps a copy of,
//! and if so which and where in it: the program writes the allocation text is lent from where it
//! knows one, and the island keeps one copy of each, so text lent again is where it was, and two
//! pieces of one allocation are as far apart as in the program, as Rust's island reads them in
//! place. What the island gives back from a copy says so, and the program finds its own text
//! there. A copy is written again only where its bytes differ: what a live borrow reads cannot
//! have changed, since the program cannot change what is borrowed.

use crate::__rydshift_extern_core::sync::atomic::{AtomicBool, Ordering};
use crate::__rydshift_extern_core::{ptr, slice, str};
use crate::__rydshift_extern_std::boxed::Box;
use crate::__rydshift_extern_std::collections::{BTreeMap, BTreeSet};
use crate::__rydshift_extern_std::convert::TryFrom;
use crate::__rydshift_extern_std::sync::{Mutex, PoisonError};
use crate::__rydshift_extern_std::vec;
use crate::__rydshift_extern_std::vec::Vec;

use super::{Decode, Encode, Input, Malformed, TooLong};

/// Where the copy of an allocation is, and how many of its bytes it has room for.
#[derive(Clone, Copy)]
struct Copied {
    at: usize,
    length: usize,
}

/// The copies: the current one of each allocation, by the program's identity of it; every one
/// whose text is the program's still, by where it starts, with its allocation; and the runs of
/// each, by where it starts, that something borrows past the call that lent them.
struct Copies {
    current: BTreeMap<u64, Copied>,
    every: BTreeMap<usize, (u64, usize)>,
    pinned: BTreeMap<usize, BTreeSet<(usize, usize)>>,
}

static COPIES: Mutex<Copies> = Mutex::new(Copies {
    current: BTreeMap::new(),
    every: BTreeMap::new(),
    pinned: BTreeMap::new(),
});

/// How long what borrows lent text does. The program keeps what a call lends until the call
/// returns; what borrows longer may outlive the program's own text, whose place another can take.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Lasting {
    Call,
    Longer,
}

/// Whether any copy was made, so text written while none is needs no lookup.
static ANY: AtomicBool = AtomicBool::new(false);

/// The byte before text in no allocation the island keeps a copy of.
const UNPLACED: u8 = 0;
/// The byte before text in one, which the allocation and where in it follow.
const PLACED: u8 = 1;

/// The allocation the text that follows is in, and where it starts there, where it says.
pub(super) fn read_placement(input: &mut Input<'_>) -> Result<Option<(u64, usize)>, Malformed> {
    match u8::decode(input)? {
        UNPLACED => Ok(None),
        PLACED => {
            let allocation = u64::decode(input)?;
            let offset = usize::try_from(u64::decode(input)?).map_err(|_| Malformed::Truncated)?;
            Ok(Some((allocation, offset)))
        }
        other => Err(Malformed::Variant(u32::from(other))),
    }
}

/// Reads past where text that follows is, for a reader that makes a value of its own of it: an
/// owned string, or text lent to be changed, which goes back where it came from.
pub(super) fn skip_placement(input: &mut Input<'_>) -> Result<(), Malformed> {
    read_placement(input).map(|_| ())
}

/// Writes that the text that follows is in no copy.
pub(super) fn write_unplaced(output: &mut Vec<u8>) -> Result<(), TooLong> {
    UNPLACED.encode(output)
}

/// Writes whether `text` is in a copy, and which allocation's and where, before it.
pub(super) fn write_placement(text: &str, output: &mut Vec<u8>) -> Result<(), TooLong> {
    match ANY.load(Ordering::Acquire).then(|| found(text)).flatten() {
        Some((allocation, offset)) => {
            PLACED.encode(output)?;
            allocation.encode(output)?;
            u64::try_from(offset)
                .map_err(|_| TooLong(offset))?
                .encode(output)
        }
        None => write_unplaced(output),
    }
}

/// The allocation whose copy `text` is in, and where in it, if any.
fn found(text: &str) -> Option<(u64, usize)> {
    let at = text.as_ptr().addr();
    // A map changed only by whole insertions is whole even where a holder panicked.
    let copies = COPIES.lock().unwrap_or_else(PoisonError::into_inner);
    let (start, (allocation, length)) = copies.every.range(..=at).next_back()?;
    let offset = at.checked_sub(*start)?;
    (offset.checked_add(text.len())? <= *length).then_some((*allocation, offset))
}

/// `text`, at `offset` in the island's copy of `allocation`, which this writes it into.
pub(super) fn placed(
    allocation: u64,
    offset: usize,
    text: &str,
    lasting: Lasting,
) -> Result<&'static str, Malformed> {
    let end = offset.checked_add(text.len()).ok_or(Malformed::Truncated)?;
    let mut copies = COPIES.lock().unwrap_or_else(PoisonError::into_inner);
    let copied = match copies.current.get(&allocation).copied() {
        // Bytes a borrow past its call reads never change while it does, as Rust's cannot: where
        // the program's differ, another allocation took the place of the one they were.
        Some(copied) if copied.length >= end && copies.moved(copied, offset, text) => {
            copies.every.remove(&copied.at);
            copies.make(allocation, copied.length.max(end), None)
        }
        Some(copied) if copied.length >= end => copied,
        // A copy too short for what the allocation now holds is left to what still borrows it,
        // and a longer one holds what it held.
        known => {
            let length = known.map_or(end, |known| end.max(known.length.saturating_mul(2)));
            copies.make(allocation, length, known)
        }
    };
    if lasting == Lasting::Longer {
        copies
            .pinned
            .entry(copied.at)
            .or_default()
            .insert((offset, end));
    }
    let at = copied.at.checked_add(offset).ok_or(Malformed::Truncated)?;
    let place = ptr::with_exposed_provenance_mut::<u8>(at);
    for (index, byte) in text.bytes().enumerate() {
        // SAFETY: `offset + index` is below `end`, within the copy's `length` bytes; a byte that
        // differs is in no run a borrow past its call reads, and the call that lent the run
        // before has returned.
        unsafe {
            let at = place.add(index);
            if at.read() != byte {
                at.write(byte);
            }
        }
    }
    drop(copies);
    // SAFETY: the bytes at `at` are `text`'s, which is UTF-8, in a copy kept for the run.
    Ok(unsafe { str::from_utf8_unchecked(slice::from_raw_parts(place.cast_const(), text.len())) })
}

impl Copies {
    /// Whether `text`, at `offset` in `copied`, differs from it in a run something borrows past
    /// the call that lent it.
    fn moved(&self, copied: Copied, offset: usize, text: &str) -> bool {
        let Some(runs) = self.pinned.get(&copied.at) else {
            return false;
        };
        // SAFETY: a copy has `length` bytes at `at`, kept for the run, which `text` lies within.
        let bytes = unsafe {
            slice::from_raw_parts(ptr::with_exposed_provenance::<u8>(copied.at), copied.length)
        };
        let end = offset.saturating_add(text.len());
        runs.range(..(end, 0))
            .filter(|(_, run_end)| *run_end > offset)
            .any(|(run_start, run_end)| {
                let from = (*run_start).max(offset);
                let to = (*run_end).min(end);
                let held = bytes.get(from..to);
                let lent = text
                    .as_bytes()
                    .get(from.saturating_sub(offset)..to.saturating_sub(offset));
                held != lent
            })
    }

    /// A copy of `allocation` of `length` bytes, which starts with what `known` holds.
    fn make(&mut self, allocation: u64, length: usize, known: Option<Copied>) -> Copied {
        let grown: &'static mut [u8] = Box::leak(vec![0_u8; length].into_boxed_slice());
        if let Some(known) = known {
            // SAFETY: a known copy has `known.length` bytes at `known.at`, kept for the run.
            let before = unsafe {
                slice::from_raw_parts(ptr::with_exposed_provenance::<u8>(known.at), known.length)
            };
            if let Some(start) = grown.get_mut(..known.length) {
                start.copy_from_slice(before);
            }
        }
        let copied = Copied {
            at: grown.as_mut_ptr().expose_provenance(),
            length,
        };
        self.current.insert(allocation, copied);
        self.every.insert(copied.at, (allocation, length));
        ANY.store(true, Ordering::Release);
        copied
    }
}
