//! What the elements of a run borrow of what their holder read, which the slots they fill take
//! over, so lends from other threads at once and past their calls share Rust's one run: values
//! only an element borrows move into its slot; the boxes of cells stay where their holder has
//! them, whose loans keep them until the last call that reaches a cell is over (`cells/loans.rs`);
//! and values lent to change, or of places moved cells refer to, are given back or sent home by
//! each lend, a copy each, with the boxes beside them kept until the last copy is (`pools.rs`).

use crate::__rydshift_extern_core::ptr;
use crate::__rydshift_extern_std::sync::Arc;
use crate::__rydshift_extern_std::vec::Vec;

use super::super::cells::referred;
use super::homes::Ending;
use super::pools::{Boxes, Counted, Homer, Keep, Lender, Pool, Taking, is_pooled};
use super::{Changed, Held, Place, give_place};

/// How many values and cells a holder kept at a point of what it read, and how many cells'
/// values deep that point is.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) struct Kept {
    pub(super) places: usize,
    pub(super) cells: usize,
    pub(super) depth: usize,
}

impl Held {
    pub(super) fn counts(&self) -> Kept {
        Kept {
            places: self.places.borrow().len(),
            cells: self.cells.borrow().len(),
            depth: referred::depth(),
        }
    }
}

/// What an element borrows of what its holder read, which decides how its slot holds it.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Share {
    /// Values only it borrows, which its slot holds from then on.
    Values,
    /// Cells, whose boxes stay where their holder has them.
    Cells,
    /// Values lent to change or of places moved cells refer to, this many, which each lend gives
    /// back or sends home a copy of, beside any cells and what the values borrow. Its reading
    /// began `depth` cells' values deep.
    Pooled { values: usize, depth: usize },
}

impl Share {
    /// How many values each copy holds of those in a pool, where an element shared so refers to
    /// the first of them.
    pub(super) fn pooled(self) -> Option<usize> {
        match self {
            Share::Pooled { values, .. } => Some(values),
            Share::Values | Share::Cells => None,
        }
    }
}

/// The holder of a run whose elements borrow what it read, which hands the slots they fill what
/// each borrows.
pub(super) struct Adopting<'lent> {
    pub(super) holder: &'lent Held,
    /// What the holder kept before it read the run, then once it had read each element.
    pub(super) bounds: Vec<Kept>,
    pub(super) shares: Vec<Share>,
}

impl<'lent> Adopting<'lent> {
    /// How the slots take over what each element of a run `holder` read borrows. None only where
    /// `bounds` does not fit what the holder kept.
    pub(super) fn of(holder: &'lent Held, bounds: Vec<Kept>) -> Option<Self> {
        let shares = {
            let places = holder.places.borrow();
            let share = |pair: &[Kept]| {
                let [start, end] = pair else {
                    return None;
                };
                let read = places.get(start.places..end.places)?;
                let depth = start.depth;
                let values = read.iter().filter(|place| is_pooled(place, depth)).count();
                Some(match (values, end.cells > start.cells) {
                    (0, false) => Share::Values,
                    (0, true) => Share::Cells,
                    (values, _) => Share::Pooled { values, depth },
                })
            };
            bounds.windows(2).map(share).collect::<Option<Vec<_>>>()?
        };
        Some(Adopting {
            holder,
            bounds,
            shares,
        })
    }

    /// The places each element read, taken from the holder in the order it read them.
    pub(super) fn take(&self) -> Vec<Vec<Place>> {
        let before = self.bounds.first().map_or(0, |kept| kept.places);
        let taken = {
            let mut places = self.holder.places.borrow_mut();
            let start = before.min(places.len());
            places.split_off(start)
        };
        let mut taken = taken.into_iter();
        let each = self.bounds.windows(2).map(|pair| {
            let count = match pair {
                [start, end] => end.places.saturating_sub(start.places),
                _ => 0,
            };
            taken.by_ref().take(count).collect()
        });
        let each: Vec<Vec<Place>> = each.collect();
        // What no element read stays the holder's.
        self.holder.places.borrow_mut().extend(taken);
        each
    }

    /// Whether the element at `position` refers only to what was lent already: reading it kept
    /// no value and no cell.
    pub(super) fn refers_to_lent(&self, position: usize) -> bool {
        let pair = self.bounds.get(position..=position.saturating_add(1));
        matches!(pair, Some([start, end]) if start == end)
    }

    /// Hands the holder back what is still its own once the slots hold the run.
    pub(super) fn hand_back(&self, back: Vec<Back>) {
        for each in back {
            match each {
                Back::Places(places) => self.holder.places.borrow_mut().extend(places),
                Back::Taker {
                    homes,
                    boxes,
                    taking,
                    changes,
                } => {
                    // Before the copy it ends, so the holder lets go of them after it.
                    self.holder.places.borrow_mut().extend(homes);
                    self.holder.place(Keep::of(boxes), None, Ending::Forgotten);
                    if changes != 0 {
                        for _ in 1..changes {
                            let counted: Option<Changed> = Some(give_place::<Counted>);
                            self.holder.place(Counted, counted, Ending::Forgotten);
                        }
                        let lender = Lender::of(Arc::clone(&taking));
                        self.holder
                            .place(lender, Some(give_place::<Lender>), Ending::Forgotten);
                    }
                    if taking.sends_home() {
                        let homer = Homer::of(taking);
                        self.holder.place(homer, None, Ending::Forgotten);
                    }
                }
            }
        }
    }
}

/// What a holder keeps of an element its slot holds, in the order the elements were read.
pub(super) enum Back {
    /// The places of its cells.
    Places(Vec<Place>),
    /// The places cells it read refer to, the boxes beside its pooled values, which the pool
    /// keeps too, and the copy of those values it gives back or sends home, `changes` of them
    /// lent to change.
    Taker {
        homes: Vec<Place>,
        boxes: Arc<Boxes>,
        taking: Arc<Taking>,
        changes: usize,
    },
}

/// A value a holder read that the element it put in a slot borrows, which the slot holds from
/// then on: the element may outlive that holder, as the last lend of it ends where it will.
pub(super) struct Adopted {
    at: usize,
    forget: unsafe fn(*mut ()),
}

impl Adopted {
    pub(super) fn of(places: Vec<Place>) -> Vec<Adopted> {
        let adopted = places.into_iter().map(|place| Adopted {
            at: place.at.expose_provenance(),
            forget: place.forget,
        });
        adopted.collect()
    }
}

/// What elements given up borrow, let go of once they are.
#[derive(Default)]
pub(super) struct Adoptions {
    adopted: Vec<Adopted>,
    pools: Vec<Arc<Pool>>,
}

impl Adoptions {
    pub(super) fn adopt(&mut self, adopted: Vec<Adopted>) {
        self.adopted.extend(adopted);
    }

    pub(super) fn pool(&mut self, pool: Option<Arc<Pool>>) {
        self.pools.extend(pool);
    }

    pub(super) fn let_go(self) {
        // What borrows was read after what it borrows.
        for adopted in self.adopted.into_iter().rev() {
            // SAFETY: the box is one a holder handed to a slot, which nothing else lets go of, and
            // the elements that borrowed it are let go of already.
            unsafe { (adopted.forget)(ptr::with_exposed_provenance_mut(adopted.at)) };
        }
        drop(self.pools);
    }
}
