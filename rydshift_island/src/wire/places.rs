//! The places of the program's values the island is lent to change. The island may put another
//! value where one is lent, by an assignment or a swap: the host is told which, before the
//! program's code may read the place and as the loan ends, and puts that value there.

use crate::__rydshift_extern_std::cell::{Cell, RefCell};
use crate::__rydshift_extern_std::mem::ManuallyDrop;
use crate::__rydshift_extern_std::vec::Vec;

use super::proxy::Proxy;

/// Where a proxy lent to change is, for as long as it is lent. The place's value is the island's
/// to drop or move out while it is lent, and the program's again as the loan ends.
pub struct Place<Of: Proxy> {
    proxy: ManuallyDrop<Of>,
    /// The entry the host knows the place by.
    place: u64,
    /// The entry of the value the host last heard is there.
    known: Cell<u64>,
}

impl<Of: Proxy> Place<Of> {
    /// The place of the value `proxy` owns, which the host holds by a reference to its place.
    pub fn of(proxy: Of) -> Self {
        let place = proxy.entry();
        Place {
            proxy: ManuallyDrop::new(proxy),
            place,
            known: Cell::new(place),
        }
    }

    pub fn lend(&mut self) -> &mut Of {
        &mut self.proxy
    }
}

/// A place whose value may have changed for another.
trait Settling {
    fn settle(&self);
}

impl<Of: Proxy> Settling for Place<Of> {
    fn settle(&self) {
        let now = self.proxy.entry();
        if now != self.known.replace(now) {
            // The value the program lets go of there is dropped by its code.
            let _out = super::homes::Out::begin();
            // SAFETY: the host reads the two entries alone.
            unsafe { host_put(self.place, now) };
        }
    }
}

impl<Of: Proxy> Drop for Place<Of> {
    fn drop(&mut self) {
        self.settle();
        // The value is the program's again: the proxy lets go of nothing.
        self.proxy.given_entry();
    }
}

/// Settles the place at an address before it is freed.
type Settle = unsafe fn(usize);

std::thread_local! {
    /// Each place kept past the statement that lent it, by its address.
    static KEPT: RefCell<Vec<(usize, Settle)>> = const { RefCell::new(Vec::new()) };
}

unsafe fn settle_at<Of: Proxy>(address: usize) {
    // SAFETY: `address` is of a place `watched` was made for, which leaves `KEPT` before it is
    // freed.
    unsafe { &*(address as *const Place<Of>) }.settle();
}

/// A place kept for a call, which the island may put a value in between two calls of the
/// program's code.
pub struct Watched<Of: Proxy>(Place<Of>);

impl<Of: Proxy> Watched<Of> {
    pub fn of(proxy: Of) -> Self {
        Watched(Place::of(proxy))
    }

    /// Lends the place, which is settled before each call of the program's code from here on:
    /// this is not moved again.
    pub fn lend(&mut self) -> &mut Of {
        let address = crate::__rydshift_extern_std::ptr::from_ref(&self.0) as usize;
        KEPT.with_borrow_mut(|kept| {
            if !kept.iter().any(|(known, _)| *known == address) {
                kept.push((address, settle_at::<Of>));
            }
        });
        self.0.lend()
    }
}

impl<Of: Proxy> Drop for Watched<Of> {
    fn drop(&mut self) {
        let address = crate::__rydshift_extern_std::ptr::from_ref(&self.0) as usize;
        KEPT.with_borrow_mut(|kept| kept.retain(|(known, _)| *known != address));
    }
}

/// Tells the host of each kept place whose value is another than it knows.
pub(super) fn settle() {
    // A place is told of outside the borrow, and the host calls nothing of the island's.
    let kept = KEPT.with_borrow(Clone::clone);
    for (address, settle) in kept {
        // SAFETY: the pair is of a `Watched` that is still kept, whose drop takes it out.
        unsafe { settle(address) };
    }
}

#[cfg(target_family = "wasm")]
#[link(wasm_import_module = "rydshift")]
unsafe extern "C" {
    #[link_name = "proxy_put"]
    fn host_put(place: u64, value: u64);
}

#[cfg(not(target_family = "wasm"))]
unsafe extern "C" {
    #[link_name = "rydshift_proxy_put"]
    fn host_put(place: u64, value: u64);
}
