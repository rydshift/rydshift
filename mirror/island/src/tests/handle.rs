//! Values that stay in the island, held by the host by their addresses.

use std::cell::Cell;
use std::rc::Rc;

use crate::wire::handle::{Address, borrow, borrow_mut, give, release, show, take};
use crate::wire::{Decode, Encode, Input};

/// A value that counts how many times it is dropped.
struct Counted {
    value: u32,
    drops: Rc<Cell<u32>>,
}

impl Drop for Counted {
    fn drop(&mut self) {
        self.drops.set(self.drops.get() + 1);
    }
}

fn counted(value: u32) -> (Counted, Rc<Cell<u32>>) {
    let drops = Rc::new(Cell::new(0));
    (
        Counted {
            value,
            drops: Rc::clone(&drops),
        },
        drops,
    )
}

#[test]
fn a_value_given_is_the_value_taken_back_and_is_dropped_once() {
    let (value, drops) = counted(7);
    let address = give(value);
    assert_eq!(drops.get(), 0);
    // SAFETY: `address` was given for a `Counted` just now, and is taken back once.
    let taken: Counted = unsafe { take(address) };
    assert_eq!(taken.value, 7);
    drop(taken);
    assert_eq!(drops.get(), 1);
}

#[test]
fn a_value_held_is_lent_and_changed_where_it_is() {
    let (value, drops) = counted(1);
    let address = give(value);
    // SAFETY: `address` is a live `Counted` that nothing else reaches while it is lent.
    unsafe { borrow_mut::<Counted>(address) }.value += 41;
    // SAFETY: as above, and nothing changes it while it is lent.
    assert_eq!(unsafe { borrow::<Counted>(address) }.value, 42);
    // SAFETY: as above.
    // SAFETY: `address` was given for a `Counted`, and is released once.
    let shown = show(unsafe { borrow::<Counted>(address) });
    assert_eq!(shown, address);
    // SAFETY: `address` was given for a `Counted`, and is released once.
    unsafe { release::<Counted>(shown) };
    assert_eq!(drops.get(), 1);
}

#[test]
fn an_address_is_the_island_s_own_width_in_its_bytes() {
    let (value, _drops) = counted(3);
    let address = give(value);
    let mut written = Vec::new();
    assert_eq!(address.encode(&mut written), Ok(()));
    assert_eq!(written.len(), size_of::<usize>());
    let mut input = Input::new(&written);
    assert_eq!(Address::decode(&mut input), Ok(address));
    assert_eq!(input.finish(), Ok(()));
    // SAFETY: `address` was given for a `Counted`, and is taken back once.
    drop(unsafe { take::<Counted>(address) });
}
