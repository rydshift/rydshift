//! Text, and a run of plain values (`lend/runs.rs`), crosses with whether it is in an allocation
//! the island keeps a copy of, and if so which and where in it: the program writes the allocation
//! it is lent from where it knows one, and the island keeps one copy of each, so what is lent
//! again is where it was, and two pieces of one allocation are as far apart as in the program, as
//! Rust's island reads them in place. What the island gives back from a copy says so, and the
//! program finds its own text there. A copy is written again only where its bytes differ: what a
//! live borrow reads cannot have changed, since the program cannot change what is borrowed. The
//! program names each allocation it let go of before the next placement it writes, whose copy is
//! let go of then.

use crate::__rydshift_extern_core::sync::atomic::{AtomicBool, Ordering};
use crate::__rydshift_extern_core::{ptr, slice, str};
use crate::__rydshift_extern_std::boxed::Box;
use crate::__rydshift_extern_std::collections::{BTreeMap, BTreeSet};
use crate::__rydshift_extern_std::convert::TryFrom;
use crate::__rydshift_extern_std::sync::{Mutex, PoisonError};
use crate::__rydshift_extern_std::vec;
use crate::__rydshift_extern_std::vec::Vec;

use super::{Decode, Encode, Input, Malformed, TooLong};

/// Where the copy of an allocation is, aligned as any plain value is, and how many of its bytes
/// it has room for.
#[derive(Clone, Copy)]
struct Copied {
    at: usize,
    length: usize,
}

/// The copies: the current one of each allocation, by the program's identity of it; every one
/// whose text is the program's still, by where it starts, with its allocation; those of each an
/// allocation outgrew; and the runs of each, by where it starts, that something borrows past the
/// call that lent them.
struct Copies {
    current: BTreeMap<u64, Copied>,
    outgrown: BTreeMap<u64, Vec<Copied>>,
    every: BTreeMap<usize, (u64, usize)>,
    pinned: BTreeMap<usize, BTreeSet<(usize, usize)>>,
}

static COPIES: Mutex<Copies> = Mutex::new(Copies {
    current: BTreeMap::new(),
    outgrown: BTreeMap::new(),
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
/// The byte before an allocation the program let go of, which another placement follows.
const RELEASED: u8 = 2;
/// The byte before text of the island's own it lends a program that reads addresses, which where
/// the text lies follows.
const ISLANDS: u8 = 3;

/// Where in the program's memory something lies: the allocation, and where in it it starts.
pub(super) type Placement = (u64, usize);

/// The allocation the text that follows is in, and where it starts there, where it says.
pub(super) fn read_placement(input: &mut Input<'_>) -> Result<Option<Placement>, Malformed> {
    loop {
        match u8::decode(input)? {
            UNPLACED => return Ok(None),
            PLACED => {
                let allocation = u64::decode(input)?;
                let offset =
                    usize::try_from(u64::decode(input)?).map_err(|_| Malformed::Truncated)?;
                return Ok(Some((allocation, offset)));
            }
            RELEASED => release(u64::decode(input)?),
            other => return Err(Malformed::Variant(u32::from(other))),
        }
    }
}

/// Lets go of the copies of `allocation`, which nothing of the program refers to: all but one
/// something borrows past the call that lent it.
fn release(allocation: u64) {
    super::lend::release_row(allocation);
    let mut copies = COPIES.lock().unwrap_or_else(PoisonError::into_inner);
    let current = copies.current.remove(&allocation);
    let outgrown = copies.outgrown.remove(&allocation).unwrap_or_default();
    for copied in outgrown.into_iter().chain(current) {
        if copies.pinned.contains_key(&copied.at) || copies.every.remove(&copied.at).is_none() {
            continue;
        }
        let words = ptr::slice_from_raw_parts_mut(
            ptr::with_exposed_provenance_mut::<u128>(copied.at),
            words(copied.length),
        );
        // SAFETY: `make` leaked the box these words are, which is let go of once, as it is in no
        // map any longer. Each borrow of it was of a call that has returned: what the program
        // lends is held until its call does, and nothing refers to this allocation.
        drop(unsafe { Box::from_raw(words) });
    }
}

/// How many words hold `length` bytes.
fn words(length: usize) -> usize {
    length.div_ceil(size_of::<u128>())
}

/// Reads past where text that follows is, for a reader that makes a value of its own of it.
pub(super) fn skip_placement(input: &mut Input<'_>) -> Result<(), Malformed> {
    read_placement(input).map(|_| ())
}

/// Writes that the text that follows is in no copy.
pub(super) fn write_unplaced(output: &mut Vec<u8>) -> Result<(), TooLong> {
    UNPLACED.encode(output)
}

/// Writes whether `text` is in a copy, and which allocation's and where, before it.
pub(super) fn write_placement(text: &str, output: &mut Vec<u8>) -> Result<(), TooLong> {
    let at = text.as_ptr().addr();
    match ANY
        .load(Ordering::Acquire)
        .then(|| found(at, text.len()))
        .flatten()
    {
        Some((allocation, offset)) => write_placed(allocation, offset, output),
        // The program places text the island lends it where the island has it.
        None if super::lent_where::is_addressed() => write_islands(at, output),
        None => write_unplaced(output),
    }
}

/// Writes that what follows is the island's own, at `at`.
fn write_islands(at: usize, output: &mut Vec<u8>) -> Result<(), TooLong> {
    ISLANDS.encode(output)?;
    u64::try_from(at).map_err(|_| TooLong(at))?.encode(output)
}

/// The length of a run, with the bit that says where it is follows it.
pub(super) fn placed_run_length(length: usize) -> Result<u32, TooLong> {
    u32::try_from(length)
        .ok()
        .filter(|written| written & super::input::PLACED_RUN == 0)
        .map(|written| written | super::input::PLACED_RUN)
        .ok_or(TooLong(length))
}

/// Writes how many elements of `run` follow, and that they are the island's own: where they lie
/// and the size and alignment of each, which a program that holds them by value has no layout of.
/// A vector's buffer starts where its elements do.
pub(super) fn write_island_run<Element>(
    run: &[Element],
    output: &mut Vec<u8>,
) -> Result<(), TooLong> {
    placed_run_length(run.len())?.encode(output)?;
    write_islands(run.as_ptr().addr(), output)?;
    for measure in [size_of::<Element>(), align_of::<Element>()] {
        u64::try_from(measure)
            .map_err(|_| TooLong(measure))?
            .encode(output)?;
    }
    Ok(())
}

/// Writes that what follows is at `offset` in `allocation`.
pub(super) fn write_placed(
    allocation: u64,
    offset: usize,
    output: &mut Vec<u8>,
) -> Result<(), TooLong> {
    PLACED.encode(output)?;
    allocation.encode(output)?;
    u64::try_from(offset)
        .map_err(|_| TooLong(offset))?
        .encode(output)
}

/// The program's allocation `run` is lent from, and which of its elements the first is, where it
/// is of one: in the copy its plain values are in, or in the slots of a row.
pub(super) fn lent_run<Element>(run: &[Element]) -> Option<Placement> {
    let size = size_of::<Element>();
    if size == 0 || run.is_empty() {
        return None;
    }
    let (at, bytes) = (run.as_ptr().addr(), size_of_val(run));
    let (allocation, offset) = ANY
        .load(Ordering::Acquire)
        .then(|| found(at, bytes))
        .flatten()
        .or_else(|| super::lend::found_in_row(at, bytes))?;
    offset
        .is_multiple_of(size)
        .then(|| offset.checked_div(size))
        .flatten()
        .map(|first| (allocation, first))
}

/// The allocation whose copy holds the `length` bytes at `at`, and where in it, if any.
fn found(at: usize, length: usize) -> Option<Placement> {
    // A map changed only by whole insertions is whole even where a holder panicked.
    let copies = COPIES.lock().unwrap_or_else(PoisonError::into_inner);
    let (start, (allocation, held)) = copies.every.range(..=at).next_back()?;
    let offset = at.checked_sub(*start)?;
    (offset.checked_add(length)? <= *held).then_some((*allocation, offset))
}

/// `text`, at `offset` in the island's copy of `allocation`, which this writes it into.
pub(super) fn placed_text(
    allocation: u64,
    offset: usize,
    text: &str,
    lasting: Lasting,
) -> Result<&'static str, Malformed> {
    let place = placed(allocation, offset, text.as_bytes(), text.len(), lasting)?;
    // SAFETY: the bytes at `place` are `text`'s, which is UTF-8, in a copy kept while the program
    // refers to the allocation.
    Ok(unsafe { str::from_utf8_unchecked(slice::from_raw_parts(place.cast_const(), text.len())) })
}

/// Where `lent`, at `offset` in `allocation`, is in the island's copy, which this writes it into
/// and gives room for `room` bytes from there.
pub(super) fn placed(
    allocation: u64,
    offset: usize,
    lent: &[u8],
    room: usize,
    lasting: Lasting,
) -> Result<*mut u8, Malformed> {
    let end = offset
        .checked_add(room.max(lent.len()))
        .ok_or(Malformed::Truncated)?;
    let mut copies = COPIES.lock().unwrap_or_else(PoisonError::into_inner);
    let copied = match copies.current.get(&allocation).copied() {
        // Bytes a borrow past its call reads never change while it does, as Rust's cannot: where
        // the program's differ, another allocation took the place of the one they were.
        Some(copied) if copied.length >= end && copies.moved(copied, offset, lent) => {
            copies.every.remove(&copied.at);
            copies.make(allocation, copied.length.max(end), None)
        }
        Some(copied) if copied.length >= end => copied,
        // A copy too short for what the allocation now holds is left to what still borrows it,
        // and a longer one holds what it held.
        known => {
            let length = known.map_or(end, |known| end.max(known.length.saturating_mul(2)));
            if let Some(known) = known {
                copies.outgrown.entry(allocation).or_default().push(known);
            }
            copies.make(allocation, length, known)
        }
    };
    if lasting == Lasting::Longer {
        copies
            .pinned
            .entry(copied.at)
            .or_default()
            .insert((offset, offset.saturating_add(lent.len())));
    }
    let at = copied.at.checked_add(offset).ok_or(Malformed::Truncated)?;
    let place = ptr::with_exposed_provenance_mut::<u8>(at);
    for (index, byte) in lent.iter().copied().enumerate() {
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
    Ok(place)
}

impl Copies {
    /// Whether `lent`, at `offset` in `copied`, differs from it in a run something borrows past
    /// the call that lent it.
    fn moved(&self, copied: Copied, offset: usize, lent: &[u8]) -> bool {
        let Some(runs) = self.pinned.get(&copied.at) else {
            return false;
        };
        // SAFETY: a copy has `length` bytes at `at`, kept while it is known, which `lent` lies within.
        let bytes = unsafe {
            slice::from_raw_parts(ptr::with_exposed_provenance::<u8>(copied.at), copied.length)
        };
        let end = offset.saturating_add(lent.len());
        runs.range(..(end, 0))
            .filter(|(_, run_end)| *run_end > offset)
            .any(|(run_start, run_end)| {
                let from = (*run_start).max(offset);
                let to = (*run_end).min(end);
                let held = bytes.get(from..to);
                held != lent.get(from.saturating_sub(offset)..to.saturating_sub(offset))
            })
    }

    /// A copy of `allocation` of `length` bytes, which starts with what `known` holds.
    fn make(&mut self, allocation: u64, length: usize, known: Option<Copied>) -> Copied {
        let grown: &'static mut [u128] = Box::leak(vec![0_u128; words(length)].into_boxed_slice());
        let at = grown.as_mut_ptr().expose_provenance();
        // SAFETY: the words hold `length` bytes, which nothing else refers to yet.
        let grown = unsafe {
            slice::from_raw_parts_mut(ptr::with_exposed_provenance_mut::<u8>(at), length)
        };
        if let Some(known) = known {
            // SAFETY: a known copy has `known.length` bytes at `known.at`, kept while it is known.
            let before = unsafe {
                slice::from_raw_parts(ptr::with_exposed_provenance::<u8>(known.at), known.length)
            };
            if let Some(start) = grown.get_mut(..known.length) {
                start.copy_from_slice(before);
            }
        }
        let copied = Copied { at, length };
        self.current.insert(allocation, copied);
        self.every.insert(copied.at, (allocation, length));
        ANY.store(true, Ordering::Release);
        copied
    }
}
