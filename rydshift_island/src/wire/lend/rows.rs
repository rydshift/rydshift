//! Runs of elements that own memory or borrow, lent where the program's allocation of them is: a
//! row for each allocation, each element in the slot it has there. The first lend of an element
//! moves the copy it read into the slot, one that overlaps it borrows that copy, and the last to
//! end takes it out, so two runs lent at once are as far apart as in the program and own each
//! element once. What an element borrows of what its holder read its slot takes over with it
//! (`adopting.rs`), so lends on other threads and past their calls share it as Rust's do. What
//! borrows past its call may be let go of long after the program's borrow is over, as where a
//! collector finds it: an element only such a borrow holds is the program's still where it
//! crossed as it does now, and otherwise its allocation gets another row.

use crate::__rydshift_extern_core::sync::atomic::{AtomicBool, Ordering};
use crate::__rydshift_extern_core::{mem, ptr, slice};
use crate::__rydshift_extern_std::alloc::{Layout, alloc, dealloc, handle_alloc_error};
use crate::__rydshift_extern_std::collections::BTreeMap;
use crate::__rydshift_extern_std::sync::{Mutex, PoisonError};
use crate::__rydshift_extern_std::thread::{self, ThreadId};
use crate::__rydshift_extern_std::vec::Vec;

use super::super::Malformed;
use super::super::allocations::Placement;
use super::super::cells::{Walker, referred};
use super::super::forget::Forget;
use super::adopting::{Adopting, Adoptions};
use super::pools::Pool;
use super::slots::Slot;

/// How the elements of a run are let go of and visited, by what the owner they are lent in is.
pub(super) struct Parting<Element> {
    pub(super) forget: fn(Vec<Element>),
    pub(super) walk: fn(&[Element], &mut Walker),
}

impl<Element> Clone for Parting<Element> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<Element> Copy for Parting<Element> {}

impl<Element: Forget> Parting<Element> {
    /// Of a slice, each of whose elements is let go of and visited.
    pub(super) const EACH: Self = Parting {
        forget: Forget::forget,
        walk: |elements, walker| elements.iter().for_each(|element| walker.visit(element)),
    };
}

/// How a holder lends the elements of a run.
pub(super) struct Lending<'bytes> {
    pub(super) sharing: Sharing,
    pub(super) access: Access,
    /// Whether what the call gives may borrow them.
    pub(super) answered: bool,
    /// How each crossed.
    pub(super) crossed: Vec<&'bytes [u8]>,
    /// What hands the slots it fills what each element borrows of what its holder read.
    pub(super) adopting: Option<Adopting<'bytes>>,
}

/// What a lend may do to the elements it borrows.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Access {
    Shared,
    /// Change them, which no other borrow of them may outlast in Rust.
    Changing,
}

/// Who may borrow the element a lend put in a slot.
#[derive(Clone, Copy)]
pub(super) enum Sharing {
    /// Any lend: the element borrows nothing a holder lets go of while another lend reaches it.
    Any,
    /// A lend for a call of the thread's, which ends before the call that put it there does, as
    /// it is that call or one within it.
    Within(ThreadId),
    /// None: what the element borrows is let go of with its holder, whenever that is.
    Alone,
}

impl Sharing {
    /// How an element is shared that a holder read, which `borrows` something the holder keeps,
    /// for a call alone or, where it is `answered`, for as long as what the call gives.
    pub(super) fn of(borrows: bool, answered: bool) -> Sharing {
        if !borrows {
            Sharing::Any
        } else if answered {
            Sharing::Alone
        } else {
            Sharing::Within(thread::current().id())
        }
    }

    /// Whether a lend of `other` may borrow an element shared so.
    fn admits(self, other: Sharing) -> bool {
        match (self, other) {
            (Sharing::Any, _) => true,
            (Sharing::Within(here), Sharing::Within(thread)) => here == thread,
            // What borrows nothing its own holder keeps may still outlast the call.
            (Sharing::Within(_), Sharing::Any | Sharing::Alone) | (Sharing::Alone, _) => false,
        }
    }
}

/// The slots of one allocation, or of one it outgrew.
struct Row {
    allocation: u64,
    layout: Layout,
    /// How many elements it has slots for.
    slots: usize,
    /// The slots that hold an element.
    filled: BTreeMap<usize, Slot>,
    /// Whether it is where the program's allocation is now, and is kept with no element in it.
    current: bool,
}

/// The rows, by where each starts, and the current one of each allocation.
struct Rows {
    every: BTreeMap<usize, Row>,
    current: BTreeMap<u64, usize>,
}

static ROWS: Mutex<Rows> = Mutex::new(Rows {
    every: BTreeMap::new(),
    current: BTreeMap::new(),
});

impl Rows {
    /// Where the row of `allocation` starts that has `slots` slots of `Element`s.
    fn row<Element>(&mut self, allocation: u64, slots: usize) -> Result<usize, Malformed> {
        let known = self.current.get(&allocation).copied();
        let mut wanted = slots;
        if let Some((at, row)) = known.and_then(|at| Some((at, self.every.get(&at)?))) {
            let element = Layout::new::<Element>();
            let fits = row.layout.align() == element.align()
                && row.slots.checked_mul(element.size()) == Some(row.layout.size());
            if fits && row.slots >= slots {
                return Ok(at);
            }
            if fits {
                wanted = slots.max(row.slots.saturating_mul(2));
            }
            self.retire(allocation);
        }
        let layout = Layout::array::<Element>(wanted).map_err(|_| Malformed::Capacity)?;
        // SAFETY: the caller asks for a slot at least, of elements that take room.
        let start = unsafe { alloc(layout) };
        if start.is_null() {
            handle_alloc_error(layout);
        }
        let at = start.expose_provenance();
        self.every.insert(
            at,
            Row {
                allocation,
                layout,
                slots: wanted,
                filled: BTreeMap::new(),
                current: true,
            },
        );
        self.current.insert(allocation, at);
        ANY.store(true, Ordering::Release);
        Ok(at)
    }

    /// The row of `allocation` is no longer where it is, and is let go of once it is empty.
    fn retire(&mut self, allocation: u64) {
        let Some(at) = self.current.remove(&allocation) else {
            return;
        };
        if let Some(row) = self.every.get_mut(&at) {
            row.current = false;
        }
        self.sweep(at);
    }

    /// Lets go of the row at `at` where nothing is in it and no allocation is there.
    fn sweep(&mut self, at: usize) {
        if self
            .every
            .get(&at)
            .is_none_or(|row| row.current || !row.filled.is_empty())
        {
            return;
        }
        if let Some(row) = self.every.remove(&at) {
            // SAFETY: `row` allocated it with this layout, and it is let go of once, as it is in
            // the map no longer.
            unsafe { dealloc(ptr::with_exposed_provenance_mut(at), row.layout) };
        }
    }
}

/// Lets go of the row of `allocation`, which nothing of the program refers to any longer.
pub(in super::super) fn release(allocation: u64) {
    ROWS.lock()
        .unwrap_or_else(PoisonError::into_inner)
        .retire(allocation);
}

/// Whether any row was made, so what is written while none is needs no lookup.
static ANY: AtomicBool = AtomicBool::new(false);

/// The allocation whose row holds the `length` bytes at `at`, and where in it, if any.
pub(in super::super) fn found(at: usize, length: usize) -> Option<Placement> {
    if !ANY.load(Ordering::Acquire) {
        return None;
    }
    let rows = ROWS.lock().unwrap_or_else(PoisonError::into_inner);
    let (start, row) = rows.every.range(..=at).next_back()?;
    let offset = at.checked_sub(*start)?;
    (offset.checked_add(length)? <= row.layout.size()).then_some((row.allocation, offset))
}

/// A run of the slots of a row, each of whose elements this borrows.
pub(super) struct Run<Element> {
    row: usize,
    first: usize,
    length: usize,
    answered: bool,
    parting: Parting<Element>,
    pub(super) at: *mut Element,
}

/// Puts `elements` in the row of the program's allocation, from the slot `first` on, with room for
/// `room` of them. A slot that holds one already keeps it. The elements back where one of them may
/// not be shared so, or where they take no room, and so lie nowhere.
pub(super) fn fill<Element>(
    (allocation, first): (u64, usize),
    elements: Vec<Element>,
    room: usize,
    lending: &Lending<'_>,
    parting: Parting<Element>,
) -> Result<Result<Run<Element>, Vec<Element>>, Malformed> {
    let length = elements.len();
    let slots = first
        .checked_add(room.max(length))
        .ok_or(Malformed::Truncated)?;
    let adopting = lending.adopting.as_ref();
    let unread = adopting.is_some_and(|adopting| adopting.shares.len() != length);
    if size_of::<Element>() == 0 || slots == 0 || lending.crossed.len() != length || unread {
        return Ok(Err(elements));
    }
    // The elements slots held already, and those replaced, then what they borrow and the copies
    // replaced, let go of after them.
    let mut copies = Vec::new();
    let mut released = Adoptions::default();
    let mut back = Vec::new();
    let run = {
        let mut rows = ROWS.lock().unwrap_or_else(PoisonError::into_inner);
        let mut start = rows.row::<Element>(allocation, slots)?;
        let run = first..first.saturating_add(length);
        let is_stale = rows.every.get(&start).is_some_and(|row| {
            let taken = row.filled.range(run.clone());
            taken.into_iter().any(|(index, slot)| {
                let position = index.saturating_sub(first);
                let crossed = lending.crossed.get(position).copied();
                let lent = adopting.is_some_and(|adopting| adopting.refers_to_lent(position));
                // A borrow past its call that a lend to change meets is over in the program.
                let is_over = lending.access == Access::Changing && slot.calls == 0;
                is_over || !slot.is_current(crossed.unwrap_or_default(), lent)
            })
        });
        if is_stale {
            rows.retire(allocation);
            start = rows.row::<Element>(allocation, slots)?;
        }
        let Some(row) = rows.every.get_mut(&start) else {
            return Ok(Err(elements));
        };
        let shares = adopting.map_or(&[][..], |adopting| adopting.shares.as_slice());
        let mut taken = row.filled.range(run);
        let admitted = taken.all(|(index, slot)| {
            let share = shares.get(index.saturating_sub(first)).copied();
            slot.is_given() || (slot.sharing.admits(lending.sharing) && slot.takes(share))
        });
        if !admitted {
            return Ok(Err(elements));
        }
        let place = ptr::with_exposed_provenance_mut::<Element>(start);
        let crossed = lending.crossed.iter().copied();
        let mut reads = adopting.map(Adopting::take).unwrap_or_default().into_iter();
        for (((index, element), crossed), position) in
            (first..).zip(elements).zip(crossed).zip(0_usize..)
        {
            let read = reads.next().unwrap_or_default();
            let share = shares.get(position).copied();
            match row.filled.get_mut(&index) {
                Some(slot) if !slot.is_given() => {
                    slot.borrow(lending.answered, crossed);
                    copies.push(element);
                    released.adopt(slot.take_over(share, read, Pool::add, &mut back));
                }
                // What the element referred to was given back: this lend's takes its place.
                Some(slot) => {
                    let mut filled = Slot::holding(lending.sharing, share, read, &mut back);
                    filled.calls = slot.calls;
                    filled.longer = slot.longer;
                    filled.crossed = mem::take(&mut slot.crossed);
                    filled.borrow(lending.answered, crossed);
                    let replaced = mem::replace(slot, filled);
                    released.adopt(replaced.adopted);
                    released.pool(replaced.pool);
                    // SAFETY: the slot holds an element, taken out once as another is written.
                    copies.push(unsafe { place.add(index).replace(element) });
                }
                None => {
                    // SAFETY: the row has more than `index` slots, and this one holds no element.
                    unsafe { place.add(index).write(element) };
                    let mut slot = Slot::holding(lending.sharing, share, read, &mut back);
                    slot.borrow(lending.answered, crossed);
                    row.filled.insert(index, slot);
                }
            }
        }
        Run {
            row: start,
            first,
            length,
            answered: lending.answered,
            parting,
            // SAFETY: the row has at least `first` slots.
            at: unsafe { place.add(first) },
        }
    };
    if let Some(adopting) = adopting {
        adopting.hand_back(back);
    }
    // Let go of with no lock held, as an element may hold what lets go of a lock's own, and as
    // copies even within a cell: the places they refer to are the slots' elements' too.
    referred::uncelled(|| {
        (parting.forget)(copies);
        released.let_go();
    });
    Ok(Ok(run))
}

impl<Element> Run<Element> {
    /// Ends the borrow of each element, and gives those nothing borrows any longer, with what
    /// they borrow, to be let go of after them.
    pub(super) fn vacate(self) -> (Vec<Element>, Adoptions) {
        let mut left = Vec::new();
        let mut released = Adoptions::default();
        let mut rows = ROWS.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(row) = rows.every.get_mut(&self.row) {
            for (index, position) in (self.first..).zip(0..self.length) {
                let Some(slot) = row.filled.get_mut(&index) else {
                    continue;
                };
                if self.answered {
                    slot.longer = slot.longer.saturating_sub(1);
                } else {
                    slot.calls = slot.calls.saturating_sub(1);
                }
                if slot.calls == 0 && slot.longer == 0 {
                    if let Some(slot) = row.filled.remove(&index) {
                        released.adopt(slot.adopted);
                        released.pool(slot.pool);
                    }
                    // SAFETY: the slot held an element, which nothing borrows now and which is
                    // taken once, as it holds none from here on.
                    left.push(unsafe { self.at.add(position).read() });
                }
            }
        }
        rows.sweep(self.row);
        (left, released)
    }
}

impl<Element> Forget for Run<Element> {
    fn forget(self) {
        let parting = self.parting;
        let (elements, adopted) = self.vacate();
        (parting.forget)(elements);
        adopted.let_go();
    }

    fn walk(&self, walker: &mut Walker) {
        // SAFETY: each slot of the run holds an element while the run borrows it.
        let elements = unsafe { slice::from_raw_parts(self.at.cast_const(), self.length) };
        (self.parting.walk)(elements, walker);
    }
}
