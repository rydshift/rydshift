//! What each lend of an element gives back or sends home where the element borrows values lent to
//! change, a `&mut T` of a `&[&mut T]`, or places a moved cell refers to: the values of the lend
//! that filled its slot stay where the element refers to them, and each later lend's own copies
//! of them wait beside them. They are the same values, as nothing writes through a shared
//! reference to a mutable one and what a cell holds is reached by its number. A lend gives back
//! or sends home a later copy while any other lend has yet to, and the first values once it is
//! the last, which leaves the slot to be filled anew. The boxes of cells such an element read stay
//! with the pool as well as with their holder, so no copy outlives a cell it refers to. A lend
//! ends its copy within its call, so before its loans of those cells end (`cells/loans.rs`), and
//! the cell is still lent, under its number, as the copy is written.

use crate::__rydshift_extern_core::{mem, ptr};
use crate::__rydshift_extern_std::sync::{Arc, Mutex, PoisonError};
use crate::__rydshift_extern_std::vec::Vec;

use super::super::cells;
use super::super::forget::Forget;
use super::super::{Give, TooLong};
use super::homes::Ending;
use super::{Changed, Place};

/// A value a holder read for an element, in a box only this holds.
struct Copied {
    at: usize,
    forget: unsafe fn(*mut ()),
    /// Gives back the value and lets go of its box, where it was lent to change.
    changed: Option<Changed>,
    ending: Ending,
}

impl Copied {
    fn of(place: Place) -> Self {
        Copied {
            at: place.at.expose_provenance(),
            forget: place.forget,
            changed: place.changed,
            ending: place.ending,
        }
    }

    fn at(&self) -> *mut () {
        ptr::with_exposed_provenance_mut(self.at)
    }

    /// How the lend that read it ends it.
    fn role(&self) -> Option<Role> {
        match self.ending {
            Ending::Given { .. } => Some(Role::Given),
            Ending::Home { number, .. } => Some(Role::Home(number)),
            Ending::Forgotten => None,
        }
    }

    /// Gives back the value, and lets go of its box.
    fn give(self, output: &mut Vec<u8>) -> Result<(), TooLong> {
        let at = self.at();
        let giving = match (self.changed, self.ending) {
            (Some(changed), Ending::Forgotten | Ending::Given { .. } | Ending::Home { .. }) => {
                Some(changed)
            }
            (None, Ending::Home { give, .. }) => Some(give),
            (None, Ending::Given { .. } | Ending::Forgotten) => None,
        };
        match giving {
            // SAFETY: the box is one a holder read, which this copy alone holds and lets go of
            // once, here.
            Some(giving) => unsafe { giving(at, output) },
            None => {
                // SAFETY: as above.
                unsafe { (self.forget)(at) };
                Ok(())
            }
        }
    }

    /// Sends the value home under `number`, and lets go of its box.
    fn send(self, number: u64) {
        let at = self.at();
        match self.ending {
            // SAFETY: as for `give`.
            Ending::Given { send } | Ending::Home { send, .. } => unsafe { send(at, number) },
            // SAFETY: as for `give`.
            Ending::Forgotten => unsafe { (self.forget)(at) },
        }
    }

    /// Lets go of the value and its box, sending nothing home.
    fn quiet(self) {
        let at = self.at();
        match self.ending {
            // SAFETY: as for `give`.
            Ending::Home { quiet, .. } => unsafe { quiet(at) },
            // SAFETY: as for `give`.
            Ending::Given { .. } | Ending::Forgotten => unsafe { (self.forget)(at) },
        }
    }

    /// Lets go of the value and its box as its own holder would.
    fn forget(self) {
        // SAFETY: as for `give`.
        unsafe { (self.forget)(self.at()) };
    }
}

/// Whether `place`, read for an element from `depth` cells' values deep, is one of the values each
/// lend of the element gives back or sends home. A place a cell the element read refers to, read
/// deeper, goes home with that cell's holder, as another lend reads the cell again by its number.
pub(super) fn is_pooled(place: &Place, depth: usize) -> bool {
    match place.ending {
        Ending::Given { .. } => true,
        Ending::Home { depth: read, .. } => read <= depth,
        Ending::Forgotten => false,
    }
}

/// How a lend ends one of the values each copy of an element holds that is given back or goes
/// home, in the order read.
#[derive(Clone, Copy)]
pub(super) enum Role {
    Given,
    /// Sent home under this number.
    Home(u64),
}

/// The values one lend read for an element, in the order it read them.
pub(super) struct Unit(Vec<Copied>);

impl Unit {
    fn of(places: Vec<Place>) -> Self {
        Unit(places.into_iter().map(Copied::of).collect())
    }

    /// The values of `places`, read for an element from `depth` cells' values deep, that each lend
    /// of it ends (`is_pooled`); apart, the places cells it read refer to, which go home with
    /// their holder; and the boxes of the rest, which hold cells or what the values borrow.
    pub(super) fn split(places: Vec<Place>, depth: usize) -> (Self, Boxes, Vec<Place>) {
        let (pooled, rest): (Vec<Place>, Vec<Place>) = places
            .into_iter()
            .partition(|place| is_pooled(place, depth));
        let (homes, boxes): (Vec<Place>, Vec<Place>) =
            rest.into_iter().partition(|place| place.ending.ends());
        (Unit::of(pooled), Boxes(Unit::of(boxes).0), homes)
    }

    /// How many of its values were lent to change.
    pub(super) fn changes(&self) -> usize {
        self.0
            .iter()
            .filter(|copied| copied.changed.is_some())
            .count()
    }

    /// How many values it holds, each given back or sent home, as many as another lend of the
    /// element reads where it reads it alike.
    pub(super) fn values(&self) -> usize {
        self.0.len()
    }

    /// How its lend ends each of its values.
    pub(super) fn roles(&self) -> Vec<Role> {
        self.0.iter().filter_map(Copied::role).collect()
    }

    fn waiting(self) -> Vec<Option<Copied>> {
        self.0.into_iter().map(Some).collect()
    }

    /// Lets go of a copy no lend takes, which sends nothing home.
    fn forget(self) {
        // What borrows was read after what it borrows.
        self.0.into_iter().rev().for_each(Copied::quiet);
    }
}

/// Boxes an element read that hold cells or what its values borrow, which stay until both their
/// holder and the pool of the element's copies let go of them.
pub(super) struct Boxes(Vec<Copied>);

impl Drop for Boxes {
    fn drop(&mut self) {
        // The holder lets go of them last once its cells went home, so what a cell holds stays.
        cells::discard(Emptied(mem::take(&mut self.0)));
    }
}

/// The boxes of `Boxes`, let go of as their cells' holder lets go of them.
struct Emptied(Vec<Copied>);

impl Forget for Emptied {
    fn forget(self) {
        // What borrows was read after what it borrows.
        self.0.into_iter().rev().for_each(Copied::forget);
    }
}

/// What a holder keeps of the boxes its element read that the pool keeps too.
pub(super) struct Keep {
    /// Held only so the boxes outlive whichever of the holder and the pool lets go first.
    _boxes: Arc<Boxes>,
}

impl Keep {
    pub(super) fn of(boxes: Arc<Boxes>) -> Self {
        Keep { _boxes: boxes }
    }
}

impl Forget for Keep {
    fn forget(self) {}
}

/// The values the element in a slot refers to.
enum First {
    /// Read by the lend that filled the slot, which some lend has yet to give back.
    Held(Unit),
    /// None: the lend that filled the slot read no value it gives back or sends home.
    Unread,
    /// Given back or sent home by the last lend that had yet to, so the element refers to what is
    /// gone.
    Given,
}

struct Copies {
    first: First,
    later: Vec<Unit>,
    /// The boxes the copies may refer to: of cells, and of what their values borrow.
    kept: Vec<Arc<Boxes>>,
}

/// The copies of the values one element in a slot borrows, which each lend of it gives back one
/// of: every lend adds the copy it takes.
pub(super) struct Pool(Mutex<Copies>);

impl Pool {
    /// Of an element that refers to no copy here, until `hold` holds one.
    pub(super) fn unread() -> Arc<Pool> {
        Arc::new(Pool(Mutex::new(Copies {
            first: First::Unread,
            later: Vec::new(),
            kept: Vec::new(),
        })))
    }

    fn copies<Answer>(&self, body: impl FnOnce(&mut Copies) -> Answer) -> Answer {
        // Nothing done under the lock panics halfway.
        body(&mut self.0.lock().unwrap_or_else(PoisonError::into_inner))
    }

    /// Holds `first`, the values the element refers to, which the lend that filled the slot read.
    pub(super) fn hold(&self, first: Unit) {
        let replaced = self.copies(|copies| mem::replace(&mut copies.first, First::Held(first)));
        match replaced {
            First::Held(replaced) => replaced.forget(),
            First::Unread | First::Given => {}
        }
    }

    /// Adds the copy a later lend read, which one lend gives back.
    pub(super) fn add(&self, later: Unit) {
        self.copies(|copies| copies.later.push(later));
    }

    /// Keeps `boxes` until the last copy is given back or sent home.
    pub(super) fn keep(&self, boxes: Arc<Boxes>) {
        self.copies(|copies| copies.kept.push(boxes));
    }

    /// Whether the values the element refers to were given back.
    pub(super) fn is_given(&self) -> bool {
        self.copies(|copies| matches!(copies.first, First::Given))
    }

    /// The copy a lend gives back: a later one while there is one, as another lend has yet to
    /// give back, and the first values once none is left. With it go the boxes kept so far, any of
    /// which it may refer to; the pool lets go of them as its last copy is taken.
    fn take(&self) -> (Option<Unit>, Vec<Arc<Boxes>>) {
        self.copies(|copies| {
            let taken = copies.later.pop().or_else(|| {
                match mem::replace(&mut copies.first, First::Given) {
                    First::Held(first) => Some(first),
                    // What was not read stays so.
                    First::Unread => {
                        copies.first = First::Unread;
                        None
                    }
                    First::Given => None,
                }
            });
            let last = copies.later.is_empty() && !matches!(copies.first, First::Held(_));
            let kept = if last {
                mem::take(&mut copies.kept)
            } else {
                copies.kept.clone()
            };
            (taken, kept)
        })
    }
}

impl Drop for Pool {
    fn drop(&mut self) {
        let copies = self.0.get_mut().unwrap_or_else(PoisonError::into_inner);
        let later = mem::take(&mut copies.later);
        let first = mem::replace(&mut copies.first, First::Given);
        later.into_iter().for_each(Unit::forget);
        if let First::Held(first) = first {
            first.forget();
        }
        // The boxes of cells go once no copy refers to them.
        drop(mem::take(&mut copies.kept));
    }
}

/// The copy one lend takes of an element's values, taken the first time either of its takers asks:
/// the lender gives back those lent to change as the call gives back, and the homer sends home
/// those of places moved cells refer to as the holder lets go.
pub(super) struct Taking {
    pool: Arc<Pool>,
    roles: Vec<Role>,
    taken: Mutex<Option<Taken>>,
}

/// The copy a lend took, each value until a taker ends it, and the boxes it may refer to.
struct Taken {
    waiting: Vec<Option<Copied>>,
    kept: Vec<Arc<Boxes>>,
}

impl Taking {
    pub(super) fn of(pool: Arc<Pool>, roles: Vec<Role>) -> Arc<Taking> {
        Arc::new(Taking {
            pool,
            roles,
            taken: Mutex::new(None),
        })
    }

    /// Whether any of its values goes home.
    pub(super) fn sends_home(&self) -> bool {
        self.roles.iter().any(|role| matches!(role, Role::Home(_)))
    }

    /// Visits, last read first, each value of the copy taken, with how this lend ends the value at
    /// its place.
    fn each(&self, mut visit: impl FnMut(Role, &mut Option<Copied>)) {
        let mut held = self.taken.lock().unwrap_or_else(PoisonError::into_inner);
        // Every lend added the copy it takes, so one is there.
        let taken = held.get_or_insert_with(|| {
            let (unit, kept) = self.pool.take();
            let waiting = unit.map_or_else(Vec::new, Unit::waiting);
            Taken { waiting, kept }
        });
        // A copy is taken only of as many such values as this lend read (`Slot::takes`).
        let roles = self.roles.iter().rev();
        for (value, role) in taken.waiting.iter_mut().rev().zip(roles) {
            visit(*role, value);
        }
    }
}

impl Drop for Taking {
    fn drop(&mut self) {
        let taken = self.taken.get_mut().unwrap_or_else(PoisonError::into_inner);
        let Some(Taken { waiting, kept }) = taken.take() else {
            return;
        };
        // What neither taker ended, then the boxes the values refer to.
        waiting.into_iter().rev().flatten().for_each(Copied::quiet);
        drop(kept);
    }
}

/// What a holder holds of an element whose slot holds its values lent to change: one copy of them
/// to give back.
pub(super) struct Lender(Arc<Taking>);

impl Lender {
    pub(super) fn of(taking: Arc<Taking>) -> Self {
        Lender(taking)
    }
}

impl Give for Lender {
    fn give(self, output: &mut Vec<u8>) -> Result<(), TooLong> {
        let mut given = Ok(());
        self.0.each(|role, value| match role {
            Role::Given => {
                if let Some(copied) = value.take() {
                    match given {
                        Ok(()) => given = copied.give(output),
                        // What is not written once writing failed is let go of.
                        Err(_) => copied.quiet(),
                    }
                }
            }
            Role::Home(_) => {}
        });
        given
    }
}

impl Forget for Lender {
    fn forget(self) {
        // The copy is taken all the same, so each other lend takes its own; what is not given
        // back goes with the taking.
        self.0.each(|_, _| {});
    }
}

/// What a holder holds of an element whose slot holds the values of places moved cells refer to:
/// one copy of them to send home under the numbers the holder read them under, as it lets go.
pub(super) struct Homer(Arc<Taking>);

impl Homer {
    pub(super) fn of(taking: Arc<Taking>) -> Self {
        Homer(taking)
    }
}

impl Forget for Homer {
    fn forget(self) {
        self.0.each(|role, value| match role {
            Role::Home(number) => {
                if let Some(copied) = value.take() {
                    copied.send(number);
                }
            }
            Role::Given => {}
        });
    }
}

/// A value lent to change of an element whose lender gives back all of them, held before it so
/// the holder counts as many places lent to change as the program does.
pub(super) struct Counted;

impl Give for Counted {
    fn give(self, _output: &mut Vec<u8>) -> Result<(), TooLong> {
        Ok(())
    }
}

impl Forget for Counted {
    fn forget(self) {}
}
