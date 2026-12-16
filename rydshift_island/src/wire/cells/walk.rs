//! What finds each cell of a value once the value is where it stays, and each value the island
//! keeps that may change: the numbers read of them, in the order their parts cross.

use crate::__rydshift_extern_core::{any::TypeId, mem, ptr};
use crate::__rydshift_extern_std::vec::Vec;

use super::super::homes::Home;
use super::super::located::{Locating, Target};
use super::super::{Forget, Malformed};
use super::foreign::identity;
use super::{Numbered, type_of, with_cells, with_local};

/// Visits the parts of a value that is where it stays, in the order they were read, and gives
/// each cell among them its address; or looks among them for what a reference refers to.
pub struct Walker {
    numbers: Vec<u64>,
    next: usize,
    locating: Option<Locating>,
}

impl Walker {
    /// A walker that looks for `target` in what it visits.
    pub(in super::super) fn locating(target: Target) -> Self {
        Walker {
            numbers: Vec::new(),
            next: 0,
            locating: Some(Locating::new(target)),
        }
    }

    /// Where the target was found, as `locating` looks for it.
    pub(in super::super) fn located(self) -> Option<(Vec<u32>, Option<(u64, u64)>)> {
        self.locating.and_then(Locating::found)
    }

    /// Visits what a part is no more than, as the host holds it: a box's value, a wrapper's,
    /// which is no part of its own where a reference into it is looked for.
    pub fn through<Part: Forget + ?Sized>(&mut self, part: &Part) {
        match self.locating.as_mut() {
            Some(locating) => {
                if locating.pass(part) {
                    part.walk(self);
                }
            }
            None => self.visit(part),
        }
    }

    pub fn visit<Part: Forget + ?Sized>(&mut self, part: &Part) {
        if let Some(locating) = self.locating.as_mut() {
            if locating.enter(part) {
                part.walk(self);
                if let Some(locating) = self.locating.as_mut() {
                    locating.leave();
                }
            }
            return;
        }
        let from = self.next;
        part.walk(self);
        let Some(first) = (self.next > from).then(|| self.numbers.get(from)).flatten() else {
            return;
        };
        let at = ptr::from_ref(part).cast::<()>().expose_provenance();
        with_cells(|cells| {
            if let Some(entry) = cells.entries.get_mut(first) {
                entry.holders.push((type_of::<Part>(), at));
            }
        });
    }

    /// The next value the island keeps, where it is numbered, which is where the program's address
    /// says: the one there and the one here are the same.
    pub fn named<Value>(&mut self, value: &Value) {
        if self.locating.is_none() {
            self.numbered(value, |_, _| {});
        }
    }

    /// Text the part being visited holds, whose bytes a reference may refer to.
    pub fn text(&mut self, text: &str) {
        if let Some(locating) = self.locating.as_mut() {
            locating.text(text);
        }
    }

    /// The next value the island keeps that may change, which the program's address leads to here
    /// from now on.
    pub fn kept<Value>(&mut self, value: &Value) {
        if self.locating.is_none() {
            self.numbered(value, Home::moved);
        }
    }

    fn numbered<Value>(&mut self, value: &Value, placed: impl FnOnce(&Home, usize)) {
        let Some(number) = self.numbers.get(self.next).copied() else {
            return;
        };
        let at = ptr::from_ref(value).expose_provenance();
        let is_placed = with_cells(|cells| {
            let Some(entry) = cells.entries.get_mut(&number) else {
                return false;
            };
            let Numbered::Kept(home) = &entry.numbered else {
                return false;
            };
            if entry.kind != type_of::<Value>() {
                return false;
            }
            placed(home, at);
            entry.at = Some(at);
            cells.numbers.insert((at, type_of::<Value>()), number);
            true
        });
        if is_placed {
            self.next = self.next.saturating_add(1);
        }
    }

    /// The cell that comes next, after those of what it holds that have numbers, which `inner`
    /// visits.
    pub(super) fn cell<Kind>(&mut self, cell: &Kind, inner: impl FnOnce(&mut Self)) {
        if self.locating.is_some() {
            inner(self);
            return;
        }
        let holds_cells = with_cells(|cells| {
            let own = self.numbers.iter().skip(self.next).enumerate();
            own.filter_map(|(before, number)| Some((before, cells.entries.get(number)?)))
                .find(|(before, entry)| entry.inner == *before && entry.kind == type_of::<Kind>())
                .is_some_and(|(before, _)| before > 0)
        });
        if holds_cells {
            inner(self);
        }
        let Some(number) = self.numbers.get(self.next).copied() else {
            return;
        };
        self.next = self.next.saturating_add(1);
        let at = ptr::from_ref(cell).expose_provenance();
        let placed = with_cells(|cells| {
            let entry = cells.entries.get_mut(&number)?;
            entry.at = Some(at);
            cells.numbers.insert((at, type_of::<Kind>()), number);
            let Numbered::Cell { borrow, .. } = entry.numbered else {
                return None;
            };
            Some((borrow, mem::take(&mut entry.borrows)))
        });
        let Some((borrow, borrows)) = placed else {
            return;
        };
        // SAFETY: the cell is where it stays, of the type its entry was made for.
        let guards = unsafe { borrow(ptr::from_ref(cell).cast(), borrows) };
        with_cells(|cells| {
            if let Some(entry) = cells.entries.get_mut(&number) {
                entry.hold(number, guards);
            }
        });
    }
}

/// The cells read since a value began to be read, which are its own.
pub struct Reading(pub(super) usize);

impl Reading {
    pub fn begin() -> Self {
        Reading(with_local(|local| local.read.len()))
    }

    /// Whether any cell was read.
    pub fn any(&self) -> bool {
        with_local(|local| local.read.len() > self.0)
    }

    /// The numbers of the cells read.
    pub fn taken(self) -> Vec<u64> {
        with_local(|local| local.read.split_off(self.0.min(local.read.len())))
    }

    /// The numbers of the cells read, and what is lent already of type `Value` with them in it.
    /// A cell lent alone before the value that holds it has no place in that value.
    pub fn found<Value>(self) -> Result<(Vec<u64>, Option<*const Value>), Malformed> {
        let numbers = with_local(|local| local.read.split_off(self.0.min(local.read.len())));
        with_cells(|cells| {
            let placed = |number: &u64| cells.entries.get(number).is_some_and(|it| it.at.is_some());
            let Some(first) = numbers.first() else {
                return Ok((numbers, None));
            };
            if !numbers.iter().any(placed) {
                return Ok((numbers, None));
            }
            if !numbers.iter().all(placed) {
                return Err(Malformed::Cell);
            }
            let holder = cells.entries.get(first).and_then(|entry| {
                let found =
                    |(kind, at): &(TypeId, usize)| (*kind == type_of::<Value>()).then_some(*at);
                let elsewhere = entry.foreign.as_ref().and_then(|holders| {
                    let kind = identity(type_of::<Value>());
                    holders
                        .iter()
                        .find_map(|(held, at)| (*held == kind).then_some(*at))
                });
                entry.holders.iter().find_map(found).or(elsewhere)
            });
            let at = holder.ok_or(Malformed::Cell)?;
            Ok((numbers, Some(ptr::with_exposed_provenance(at))))
        })
    }
}

/// Gives each cell of `value`, which is where it stays, its address.
pub fn place<Value: Forget + ?Sized>(value: &Value, numbers: Vec<u64>) {
    Walker {
        numbers,
        next: 0,
        locating: None,
    }
    .visit(value);
}

/// Gives each cell of `elements`, which are where they stay, its address.
pub fn place_elements<Element: Forget>(elements: &[Element], numbers: Vec<u64>) {
    let mut walker = Walker {
        numbers,
        next: 0,
        locating: None,
    };
    elements.iter().for_each(|element| walker.visit(element));
}
