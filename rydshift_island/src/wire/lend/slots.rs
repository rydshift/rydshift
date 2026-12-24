//! What borrows the element in a slot of a row (`rows.rs`), and how the slot holds what the
//! element borrows of what its holder read (`adopting.rs`, `pools.rs`).

use crate::__rydshift_extern_std::sync::Arc;
use crate::__rydshift_extern_std::vec::Vec;

use super::Place;
use super::adopting::{Adopted, Back, Share};
use super::pools::{Boxes, Pool, Taking, Unit};
use super::rows::Sharing;

/// What borrows the element in a slot.
pub(super) struct Slot {
    /// The borrows of calls, which the program's own outlive.
    pub(super) calls: usize,
    /// The borrows past their call, which may outlive the program's own.
    pub(super) longer: usize,
    pub(super) sharing: Sharing,
    /// How the element crossed, where a borrow past its call holds it.
    pub(super) crossed: Vec<u8>,
    /// What the element borrows of what the holder that put it there read.
    pub(super) adopted: Vec<Adopted>,
    /// The copies of what it borrows lent to change or of places moved cells refer to, which each
    /// lend of it gives back or sends home one of.
    pub(super) pool: Option<Arc<Pool>>,
    /// How what it refers to is held, as the lend that put it there borrowed it.
    refers: Option<Share>,
    /// How many values each copy in the pool holds, once it holds one.
    pooled: Option<usize>,
}

impl Slot {
    /// A slot for an element a lend shared as `sharing` read, which borrows what `read` holds as
    /// `share` says, handing back to its holder what stays the holder's.
    pub(super) fn holding(
        sharing: Sharing,
        share: Option<Share>,
        read: Vec<Place>,
        back: &mut Vec<Back>,
    ) -> Slot {
        let mut slot = Slot {
            calls: 0,
            longer: 0,
            sharing,
            crossed: Vec::new(),
            adopted: Vec::new(),
            pool: None,
            refers: share,
            pooled: None,
        };
        slot.adopted = slot.take_over(share, read, Pool::hold, back);
        slot
    }

    /// Takes over what a lend's element borrows of what `read` holds as `share` says, `put`
    /// putting its copies in the pool, and hands back to its holder what stays the holder's: the
    /// values only it borrows, which no other lend's element refers to.
    pub(super) fn take_over(
        &mut self,
        share: Option<Share>,
        read: Vec<Place>,
        put: fn(&Pool, Unit),
        back: &mut Vec<Back>,
    ) -> Vec<Adopted> {
        match share {
            Some(Share::Values) => return Adopted::of(read),
            Some(Share::Cells) => back.push(Back::Places(read)),
            Some(Share::Pooled { depth, .. }) => {
                let (unit, boxes, homes) = Unit::split(read, depth);
                let (roles, changes) = (unit.roles(), unit.changes());
                let boxes = Arc::new(boxes);
                let pool = self.put_in_pool(unit, Arc::clone(&boxes), put);
                back.push(Back::Taker {
                    homes,
                    boxes,
                    taking: Taking::of(pool, roles),
                    changes,
                });
            }
            // A lend that hands its slots nothing keeps what it read.
            None => {}
        }
        Vec::new()
    }

    /// Puts `unit` in the slot's pool with `put`, keeping `boxes` there first, as any lend may
    /// take the unit once it is there.
    fn put_in_pool(&mut self, unit: Unit, boxes: Arc<Boxes>, put: fn(&Pool, Unit)) -> Arc<Pool> {
        if self.pooled.is_none() {
            self.pooled = Some(unit.values());
        }
        let pool = self.pool.get_or_insert_with(Pool::unread);
        pool.keep(boxes);
        put(pool, unit);
        Arc::clone(pool)
    }

    /// Whether a lend whose element borrows as `share` says may borrow the element here: where it
    /// refers to the first copies in its pool, only one that adds a copy, which those outlast, and
    /// a copy only of as many values as the pool's others, which a lend gives back or sends home.
    pub(super) fn takes(&self, share: Option<Share>) -> bool {
        let refers = self.refers.and_then(Share::pooled);
        match (share.and_then(Share::pooled), self.pooled) {
            (Some(values), Some(pooled)) => values == pooled,
            (Some(_), None) => true,
            (None, _) => refers.is_none(),
        }
    }

    /// Whether what the element refers to lent to change was given back, so it refers to nothing.
    pub(super) fn is_given(&self) -> bool {
        self.pool.as_ref().is_some_and(|pool| pool.is_given())
    }

    /// Whether the element is the program's as it is now, which crosses as `crossed`, or, where it
    /// refers to cells, refers only to what is lent already, as those cells are.
    pub(super) fn is_current(&self, crossed: &[u8], refers_to_lent: bool) -> bool {
        self.calls != 0
            || self.crossed == crossed
            || self.is_given()
            || (self.refers == Some(Share::Cells) && refers_to_lent)
    }

    pub(super) fn borrow(&mut self, answered: bool, crossed: &[u8]) {
        if answered {
            self.longer = self.longer.saturating_add(1);
            self.crossed = crossed.to_vec();
        } else {
            self.calls = self.calls.saturating_add(1);
        }
    }
}
