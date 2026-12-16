//! Where a value the host holds by its address is while what holds it on the program's side is in
//! the island too. One the program lends, or shares an allocation of, inside another value is
//! read into that value as its bits. One nothing changes is the same in both places, so its home,
//! the box the host names, stays as it was. One that may change through a shared reference has one
//! place at a time: the host's address leads to where it is until it is back home. An outer frame
//! of the island may hold a reference into its home meanwhile, which the program's code may reach
//! in a call out of the island: for each such call the value is home, and back where it was after.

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
        let away = Away {
            at,
            size: self.size,
            out: 0,
        };
        MOVED.with_borrow_mut(|moved| moved.entry(self.at).or_default().push(away));
    }
}

impl Drop for Home {
    fn drop(&mut self) {
        MOVED.with_borrow_mut(|moved| moved.remove(&self.at));
        // SAFETY: `free` is of the type of the value the box was made for.
        unsafe { (self.free)(self.at, self.extent) };
    }
}

/// Where a value is that its home holds no longer.
#[derive(Clone, Copy)]
struct Away {
    at: usize,
    size: usize,
    /// How many calls out of the island are under way that began while it was here, for each of
    /// which it is home.
    out: usize,
}

thread_local! {
    /// The homes of the values read since what holds them began to be read.
    static LEFT: RefCell<Vec<Home>> = const { RefCell::new(Vec::new()) };
    /// Where each value is whose home holds it no longer, the last place it went last. Such a
    /// value is of a type no other thread reaches through a shared reference.
    static MOVED: RefCell<BTreeMap<usize, Vec<Away>>> = const { RefCell::new(BTreeMap::new()) };
}

/// Copies the `size` bytes of a value at `from` to `to`.
///
/// # Safety
///
/// Both are places of the value's size, apart, the one at `to` holding nothing to drop.
unsafe fn copied(from: usize, to: usize, size: usize) {
    // SAFETY: as the caller says.
    unsafe {
        ptr::copy_nonoverlapping(
            ptr::with_exposed_provenance::<u8>(from),
            ptr::with_exposed_provenance_mut::<u8>(to),
            size,
        );
    }
}

/// A call out of the island to the program's code under way, for which each value away from its
/// home is there.
pub struct Out(());

impl Out {
    pub fn begin() -> Out {
        MOVED.with_borrow_mut(|moved| {
            for (home, places) in moved.iter_mut() {
                if let Some(away) = places.last_mut() {
                    if away.out == 0 {
                        // SAFETY: the home is a box of the value's size, which holds a copy of it
                        // that nothing drops.
                        unsafe { copied(away.at, *home, away.size) };
                    }
                    away.out = away.out.saturating_add(1);
                }
            }
        });
        Out(())
    }
}

impl Drop for Out {
    fn drop(&mut self) {
        MOVED.with_borrow_mut(|moved| {
            for (home, places) in moved.iter_mut() {
                if let Some(away) = places.last_mut() {
                    away.out = away.out.saturating_sub(1);
                    if away.out == 0 {
                        // SAFETY: as in `begin`, the other way.
                        unsafe { copied(*home, away.at, away.size) };
                    }
                }
            }
        });
    }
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

/// Moves the value the host holds at `home` back there from where it last went, which nothing
/// reads again.
pub fn come_home(home: usize) {
    let left = MOVED.with_borrow_mut(|moved| {
        let places = moved.get_mut(&home)?;
        let away = places.pop();
        if places.is_empty() {
            moved.remove(&home);
        }
        away
    });
    if let Some(away) = left.filter(|away| away.out == 0) {
        // SAFETY: the home is a box of the value's size, apart from where the value is, which
        // holds it until it is let go of by forgetting it.
        unsafe { copied(away.at, home, away.size) };
    }
}

/// Where the value the host holds at `address` is.
pub fn now(address: usize) -> usize {
    MOVED.with_borrow(
        |moved| match moved.get(&address).and_then(|places| places.last()) {
            Some(away) if away.out == 0 => away.at,
            Some(_) | None => address,
        },
    )
}

/// The host's address of the value of `Value`'s type that is at `at`.
pub fn home_of<Value: ?Sized>(at: usize) -> usize {
    super::cells::kept::home_at::<Value>(at).unwrap_or(at)
}
