//! Values that stay in the island, held by the host by their addresses.

use std::cell::Cell;
use std::rc::Rc;

use crate::wire::handle::{
    Address, Elements, borrow, borrow_elements, borrow_elements_mut, borrow_mut, give, release,
    show, show_elements, take,
};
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

#[test]
fn a_slice_held_is_lent_where_its_elements_are_and_changed_there() {
    let (first, first_drops) = counted(1);
    let (second, second_drops) = counted(2);
    let mut held = vec![first, second];
    let elements = show_elements(&held);
    assert_eq!(elements.length, 2);
    // SAFETY: `elements` is `held`'s, which only this borrow reaches while it lasts.
    for value in unsafe { borrow_elements_mut::<Counted>(elements) } {
        value.value *= 10;
    }
    // SAFETY: as above, and nothing changes it while it is lent.
    let lent = unsafe { borrow_elements::<Counted>(elements) };
    assert_eq!(
        lent.iter().map(|value| value.value).collect::<Vec<_>>(),
        [10, 20]
    );
    assert_eq!(held.first().map(|value| value.value), Some(10));
    held.clear();
    assert_eq!((first_drops.get(), second_drops.get()), (1, 1));
}

#[test]
fn an_empty_slice_is_lent_as_none_where_it_would_start() {
    let held: Vec<Counted> = Vec::new();
    let elements = show_elements(&held);
    // SAFETY: `elements` is `held`'s, which nothing changes while it is lent.
    assert!(unsafe { borrow_elements::<Counted>(elements) }.is_empty());
}

#[test]
fn elements_are_where_they_start_and_how_many_in_the_island_s_width() {
    let held = [3_u16, 4, 5];
    let elements = show_elements(&held);
    let mut written = Vec::new();
    assert_eq!(elements.encode(&mut written), Ok(()));
    assert_eq!(written.len(), 2 * size_of::<usize>());
    assert_eq!(
        written.get(size_of::<usize>()..),
        Some(&3_usize.to_le_bytes()[..])
    );
    let mut input = Input::new(&written);
    assert_eq!(Elements::decode(&mut input), Ok(elements));
    assert_eq!(input.finish(), Ok(()));
}
