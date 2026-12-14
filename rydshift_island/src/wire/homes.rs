//! Where a value the host holds by its address is while what holds it on the program's side is in
//! the island too. One the program lends, or shares an allocation of, inside another value is
//! read into that value as its bits. One nothing changes is the same in both places, so its home,
//! the box the host names, stays as it was. One that may change through a shared reference has one
//! place at a time: the host's address leads to where it is until it is back home.

use crate::__rydshift_extern_core::mem::{self, ManuallyDrop};
use crate::__rydshift_extern_core::ptr::{self, Pointee};
use crate::__rydshift_extern_std::cell::RefCell;
use crate::__rydshift_extern_std::collections::BTreeMap;
use crate::__rydshift_extern_std::{sync::Arc, thread_local, vec::Vec};

use super::handle::{Extent, Placed};

/// The box of a value another place has taken over, freed without a destructor as this drops.
pub struct Home {
    at: usize,
    extent: usize,
    size: usize,
    free: unsafe fn(usize, usize),
}

/// What another crate's codec makes a `Home` of its own of.
pub type HomeParts = (usize, usize, usize, unsafe fn(usize, usize));

unsafe fn free<Value: ?Sized>(at: usize, extent: usize)
where
    <Value as Pointee>::Metadata: Extent,
{
    // SAFETY: the caller gives the words of a pointer to a box `give` made.
    let placed = unsafe { Placed::<Value>::of_words(at, extent) };
    // SAFETY: the box is let go of once, and its value is another place's.
    drop(unsafe { Arc::from_raw(placed.home() as *const ManuallyDrop<Value>) });
}

impl Home {
    /// The home of the value at `placed`.
    ///
    /// # Safety
    ///
    /// `placed` was given by `give` or `give_boxed`, and the value is another place's to drop.
    pub unsafe fn of<Value: ?Sized>(placed: Placed<Value>) -> Home
    where
        <Value as Pointee>::Metadata: Extent,
    {
        Home {
            at: placed.address.0,
            extent: placed.extent.word(),
            // SAFETY: the value is live where the host holds it.
            size: mem::size_of_val(unsafe { &*placed.home() }),
            free: free::<Value>,
        }
    }

    pub fn into_parts(self) -> HomeParts {
        let parts = (self.at, self.extent, self.size, self.free);
        mem::forget(self);
        parts
    }

    /// The home another crate's codec gave as `parts`.
    ///
    /// # Safety
    ///
    /// `parts` is what `into_parts` gave, once.
    pub unsafe fn from_parts((at, extent, size, free): HomeParts) -> Home {
        Home {
            at,
            extent,
            size,
            free,
        }
    }

    /// Has the value where it is move back here, if it is anywhere else, with nothing freed.
    pub fn settle(self) {
        come_home(self.at);
        mem::forget(self);
    }

    /// Has the host's address lead to `at`, where the value is until it comes home.
    pub fn moved(&self, at: usize) {
        MOVED.with_borrow_mut(|moved| moved.insert(self.at, (at, self.size)));
    }
}

impl Drop for Home {
    fn drop(&mut self) {
        MOVED.with_borrow_mut(|moved| moved.remove(&self.at));
        // SAFETY: `free` is of the type of the value the box was made for.
        unsafe { (self.free)(self.at, self.extent) };
    }
}

thread_local! {
    /// The homes of the values read since what holds them began to be read.
    static LEFT: RefCell<Vec<Home>> = const { RefCell::new(Vec::new()) };
    /// Where each value is whose home holds it no longer, and its size. Such a value is of a type
    /// no other thread reaches through a shared reference.
    static MOVED: RefCell<BTreeMap<usize, (usize, usize)>> =
        const { RefCell::new(BTreeMap::new()) };
}

/// Notes that the value of `home` was read as its bits into what is being read.
pub fn leave(home: Home) {
    LEFT.with_borrow_mut(|left| left.push(home));
}

/// The homes left since a value began to be read, which are of the values in it.
pub struct Leaving(usize);

impl Leaving {
    pub fn begin() -> Leaving {
        Leaving(LEFT.with_borrow(Vec::len))
    }

    pub fn left(self) -> Vec<Home> {
        LEFT.with_borrow_mut(|left| left.split_off(self.0.min(left.len())))
    }
}

/// Moves the value the host holds at `home` back there from where it is, which nothing reads again.
pub fn come_home(home: usize) {
    if let Some((from, size)) = MOVED.with_borrow_mut(|moved| moved.remove(&home)) {
        // SAFETY: the home is a box of the value's size, apart from where the value is, which
        // holds it until it is let go of by forgetting it.
        unsafe {
            ptr::copy_nonoverlapping(
                ptr::with_exposed_provenance::<u8>(from),
                ptr::with_exposed_provenance_mut::<u8>(home),
                size,
            );
        }
    }
}

/// Where the value the host holds at `address` is.
pub fn now(address: usize) -> usize {
    MOVED.with_borrow(|moved| moved.get(&address).map_or(address, |(at, _)| *at))
}

/// The host's address of the value of `Value`'s type that is at `at`.
pub fn home_of<Value: ?Sized>(at: usize) -> usize {
    super::cells::home_at::<Value>(at).unwrap_or(at)
}
