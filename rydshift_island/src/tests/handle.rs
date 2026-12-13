//! Values that stay in the island, held by the host by their addresses.

use std::cell::Cell;
use std::rc::Rc;
use std::{boxed::Box, vec, vec::Vec};

use crate::wire::handle::{
    Address, Elements, Placed, borrow, borrow_elements, borrow_elements_mut, borrow_mut,
    borrow_placed, borrow_placed_mut, copied, give, give_boxed, release, release_placed, show,
    show_elements, take,
};
use crate::wire::{Decode, Encode, Input, Malformed};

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

/// Reads a value as the codec the compiler writes for one the island keeps does.
impl Decode for Counted {
    fn decode(input: &mut Input<'_>) -> Result<Self, Malformed> {
        let address = Address::decode(input)?;
        // SAFETY: each test hands over an address given for a `Counted`, once where it is given
        // up, and forgets the copy of one that is not.
        Ok(unsafe {
            if input.gives_up() {
                take(address)
            } else {
                copied(address)
            }
        })
    }
}

#[test]
fn a_value_inside_another_is_moved_where_the_host_gives_it_up_and_copied_where_it_lends_it() {
    let (value, drops) = counted(7);
    let mut bytes = Vec::new();
    assert_eq!(1_u8.encode(&mut bytes), Ok(()));
    assert_eq!(give(value).encode(&mut bytes), Ok(()));
    let lent = Option::<Counted>::decode(&mut Input::new(&bytes));
    assert!(matches!(&lent, Ok(Some(lent)) if lent.value == 7));
    std::mem::forget(lent);
    let mut input = Input::new(&bytes);
    let taken = input.giving_up(Option::<Counted>::decode);
    assert!(matches!(&taken, Ok(Some(taken)) if taken.value == 7));
    assert!(!input.gives_up());
    assert_eq!(drops.get(), 0);
    drop(taken);
    assert_eq!(drops.get(), 1);
}

#[test]
fn what_a_value_was_read_of_is_dropped_where_the_rest_of_it_is_malformed() {
    let (value, drops) = counted(1);
    let mut bytes = Vec::new();
    assert_eq!(give(value).encode(&mut bytes), Ok(()));
    bytes.push(2);
    let mut input = Input::new(&bytes);
    let taken = input.giving_up(<(Counted, bool)>::decode);
    assert!(taken.is_err());
    assert!(!input.gives_up());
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
    assert_eq!(shown.address, address);
    // SAFETY: `address` was given for a `Counted`, and is released once.
    unsafe { release::<Counted>(shown.address) };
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

/// A value whose size only a pointer to it knows: its bytes end it.
#[repr(transparent)]
struct Spelled([u8]);

impl Spelled {
    fn new(bytes: &[u8]) -> &Spelled {
        // SAFETY: `Spelled` is `repr(transparent)` over the slice, so a pointer to one is a
        // pointer to the other with the same length.
        unsafe { &*(core::ptr::from_ref(bytes) as *const Spelled) }
    }
}

/// What a value ends in, whose size only a pointer to it knows.
trait Named {
    fn name(&self) -> &'static str;
}

impl Named for u8 {
    fn name(&self) -> &'static str {
        "byte"
    }
}

#[test]
fn a_value_ending_in_a_slice_is_shown_with_its_length_and_lent_back_whole() {
    let bytes = [3_u8, 1, 4, 1, 5];
    let shown = show(Spelled::new(&bytes[1..4]));
    assert_eq!(shown.extent, 3);
    let mut written = Vec::new();
    shown.encode(&mut written).unwrap();
    assert_eq!(written.len(), 2 * size_of::<usize>());
    let read = Placed::<Spelled>::decode(&mut Input::new(&written)).unwrap();
    // SAFETY: `read` is where `bytes` is lent, which nothing changes while it is.
    assert_eq!(&unsafe { borrow_placed(read) }.0, &[1, 4, 1]);
}

#[test]
fn a_sized_value_is_placed_by_its_address_alone() {
    let value = 9_u32;
    let shown = show(&value);
    let mut written = Vec::new();
    shown.encode(&mut written).unwrap();
    assert_eq!(written.len(), size_of::<usize>());
    let read = Placed::<u32>::decode(&mut Input::new(&written)).unwrap();
    // SAFETY: `read` is where `value` is lent, which nothing changes while it is.
    assert_eq!(*unsafe { borrow_placed(read) }, 9);
}

#[test]
fn a_boxed_value_ending_in_a_slice_is_given_changed_and_released() {
    let boxed: Box<[Counted]> = vec![counted(1).0, counted(2).0].into_boxed_slice();
    let drops: Vec<Rc<Cell<u32>>> = boxed.iter().map(|held| Rc::clone(&held.drops)).collect();
    let placed = give_boxed(boxed);
    assert_eq!(placed.extent, 2);
    // SAFETY: `placed` was given for the slice, which nothing else reaches while it is lent.
    let changed = unsafe { borrow_placed_mut(placed) };
    if let Some(second) = changed.get_mut(1) {
        second.value = 20;
    }
    // SAFETY: as above, and nothing changes it while it is lent.
    let values: Vec<u32> = unsafe { borrow_placed(placed) }
        .iter()
        .map(|held| held.value)
        .collect();
    assert_eq!(values, vec![1, 20]);
    // SAFETY: `placed` was given for the slice, and is released once.
    unsafe { release_placed(placed) };
    assert!(drops.iter().all(|count| count.get() == 1));
}

#[test]
fn a_value_ending_in_a_trait_object_is_placed_with_its_vtable() {
    let boxed: Box<dyn Named> = Box::new(7_u8);
    let placed = give_boxed(boxed);
    let mut written = Vec::new();
    placed.encode(&mut written).unwrap();
    assert_eq!(written.len(), 2 * size_of::<usize>());
    let read = Placed::<dyn Named>::decode(&mut Input::new(&written)).unwrap();
    // SAFETY: `read` is where the box is, which nothing changes while it is lent.
    assert_eq!(unsafe { borrow_placed(read) }.name(), "byte");
    // SAFETY: `read` was given for the box, and is released once.
    unsafe { release_placed(read) };
}
