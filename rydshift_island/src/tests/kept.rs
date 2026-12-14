//! What an export's call keeps, the call further out a frame keeps it in, and island values a
//! call takes side by side as a slice.

use std::cell::Cell;
use std::rc::Rc;
use std::vec::Vec;

use crate::wire::handle::{Placed, borrow_storing_mut, give, release};
use crate::wire::island_values::{bind, within};
use crate::wire::kept::{Frame, depth, keep, keep_shared};

/// Says how many times it is dropped.
struct Counted(Rc<Cell<u32>>);

impl Drop for Counted {
    fn drop(&mut self) {
        self.0.set(self.0.get() + 1);
    }
}

#[test]
fn a_frame_frees_what_its_call_kept_as_it_ends() {
    let drops = Rc::new(Cell::new(0));
    {
        let _frame = Frame::enter();
        // SAFETY: the reference is not used past the frame.
        let _kept = unsafe { keep(Counted(Rc::clone(&drops))) };
        assert_eq!(drops.get(), 0);
    }
    assert_eq!(drops.get(), 1);
}

#[test]
fn a_frame_kept_in_another_keeps_there() {
    let drops = Rc::new(Cell::new(0));
    {
        let _outer = Frame::enter();
        let outer = depth();
        {
            let _inner = Frame::kept_in(outer.unwrap_or_default());
            assert_eq!(depth(), outer);
            // SAFETY: the reference is not used past the outer frame.
            let _kept = unsafe { keep(Counted(Rc::clone(&drops))) };
        }
        assert_eq!(drops.get(), 0);
    }
    assert_eq!(drops.get(), 1);
}

#[test]
fn an_island_value_method_keeps_in_the_frame_that_bound_its_family() {
    let drops = Rc::new(Cell::new(0));
    {
        let _outer = Frame::enter();
        let _bound = bind(&[("__RydshiftIslandValueKept", 1)]);
        {
            // The program calls the method's export, which enters a frame of its own first.
            let _export = Frame::enter();
            let _within = within("__RydshiftIslandValueKept");
            // SAFETY: the reference is not used past the outer frame.
            let _kept = unsafe { keep(Counted(Rc::clone(&drops))) };
        }
        assert_eq!(drops.get(), 0);
    }
    assert_eq!(drops.get(), 1);
}

#[test]
fn a_method_of_an_unbound_island_value_keeps_for_its_own_call() {
    let drops = Rc::new(Cell::new(0));
    {
        let _outer = Frame::enter();
        {
            let _export = Frame::enter();
            let _within = within("__RydshiftIslandValueUnbound");
            // SAFETY: the reference is not used past the frame.
            let _kept = unsafe { keep(Counted(Rc::clone(&drops))) };
        }
        assert_eq!(drops.get(), 1);
    }
}

/// The table of a type of the tests', which calls no function.
#[derive(Clone, Copy)]
struct Plain;

impl crate::wire::island_values::Table for Plain {
    fn same(&self, _other: &Self) -> bool {
        true
    }
}

#[test]
fn island_values_are_lent_side_by_side_and_written_back_where_changed() {
    use crate::wire::gathered::{Gathered, Gathering};
    use crate::wire::island_values::{give, release, value};
    let entries = [give(1_u32, Plain), give(2_u32, Plain), give(3_u32, Plain)];
    {
        // SAFETY: the entries hold `u32`s of `Plain`, and nothing else reaches them here.
        let gathered =
            unsafe { Gathered::<u32>::of::<Plain>(entries.into_iter(), Gathering::Read) };
        assert_eq!(gathered.as_ref().map(Gathered::values), Ok(&[1, 2, 3][..]));
    }
    {
        // SAFETY: as above.
        let gathered =
            unsafe { Gathered::<u32>::of::<Plain>(entries.into_iter(), Gathering::Changed) };
        assert!(gathered.is_ok());
        if let Ok(mut gathered) = gathered {
            for value in gathered.values_mut() {
                *value = value.saturating_mul(10);
            }
        }
    }
    // SAFETY: as above.
    let read: Vec<Option<u32>> = entries
        .iter()
        .map(|entry| unsafe { value::<Plain, u32>(*entry) }.ok().copied())
        .collect();
    assert_eq!(read, [Some(10), Some(20), Some(30)]);
    for entry in entries {
        release(entry);
    }
}

#[test]
fn a_cell_changed_through_a_shared_slice_is_written_back() {
    use crate::wire::gathered::{Gathered, Gathering};
    use crate::wire::island_values::{give, release, value};
    let entries = [give(Cell::new(1_u8), Plain), give(Cell::new(2_u8), Plain)];
    {
        // SAFETY: the entries hold cells of `Plain`, and nothing else reaches them here.
        let gathered =
            unsafe { Gathered::<Cell<u8>>::of::<Plain>(entries.into_iter(), Gathering::Celled) };
        if let Ok(gathered) = &gathered {
            for cell in gathered.values() {
                cell.set(cell.get().saturating_add(5));
            }
        }
        assert!(gathered.is_ok());
    }
    let read: Vec<Option<u8>> = entries
        .iter()
        .map(|entry| {
            // SAFETY: as above.
            unsafe { value::<Plain, Cell<u8>>(*entry) }
                .ok()
                .map(Cell::get)
        })
        .collect();
    assert_eq!(read, [Some(6), Some(7)]);
    for entry in entries {
        release(entry);
    }
}

#[test]
fn an_entry_of_another_type_is_not_gathered() {
    use crate::wire::gathered::{Gathered, Gathering};
    use crate::wire::island_values::{give, release};
    let entry = give(1_u32, Plain);
    // SAFETY: the entry is read as what it is not, which the table refuses.
    let gathered = unsafe { Gathered::<u64>::of::<Plain>([entry].into_iter(), Gathering::Read) };
    assert!(gathered.is_err());
    release(entry);
}

#[test]
fn one_island_value_is_lent_where_it_is_however_it_is_held() {
    use crate::wire::gathered::{Gathered, Gathering};
    use crate::wire::island_values::{lend, value};
    let held = Cell::new(4_u8);
    let lent = lend(&held, Plain);
    {
        // SAFETY: the entry lends a cell of `Plain`, and nothing else reaches it here.
        let gathered = unsafe {
            Gathered::<Cell<u8>>::of::<Plain>([lent.entry()].into_iter(), Gathering::Celled)
        };
        if let Ok(gathered) = &gathered {
            for cell in gathered.values() {
                cell.set(9);
            }
        }
        assert!(gathered.is_ok());
    }
    // SAFETY: as above.
    let read = unsafe { value::<Plain, Cell<u8>>(lent.entry()) }
        .ok()
        .map(Cell::get);
    assert_eq!((read, held.get()), (Some(9), 9));
}

#[test]
fn a_value_that_stores_a_borrow_keeps_what_the_calls_that_lent_it_kept() {
    let drops = Rc::new(Cell::new(0));
    let address = give(Vec::<*const Counted>::new());
    for _ in 0..2 {
        let _frame = Frame::enter();
        // SAFETY: the borrow ends with the frame, or with the value that stores it.
        let kept = unsafe { keep_shared(Counted(Rc::clone(&drops))) };
        // SAFETY: `address` is a live vector that nothing else reaches while it is lent.
        let stored: &mut Vec<*const Counted> = unsafe { borrow_storing_mut(Placed::at(address)) };
        stored.push(kept);
    }
    assert_eq!(drops.get(), 0);
    // SAFETY: `address` was given for this vector, and is released once.
    unsafe { release::<Vec<*const Counted>>(address) };
    assert_eq!(drops.get(), 2);
}

/// The table of a `Copy` type of the tests', whose values the program copies.
#[derive(Clone, Copy)]
struct Marked;

impl crate::wire::island_values::Table for Marked {
    const COPIES: crate::wire::island_values::Copies = crate::wire::island_values::Copies::ForCall;

    fn same(&self, _other: &Self) -> bool {
        true
    }
}

#[test]
fn copies_of_an_island_value_are_of_one_entry_until_one_is_changed() {
    use crate::wire::island_values::{bind, give, renew, take, value, value_mut};
    let call = bind(&[]);
    let first = give(7_u32, Marked);
    // Each copy gives the value, and leaves it for the others.
    assert_eq!(take::<Marked, u32>(first), Ok(7));
    assert_eq!(take::<Marked, u32>(first), Ok(7));
    let changed = renew(first);
    assert_ne!(changed, first);
    // SAFETY: the entry holds a `u32` of `Marked`, and nothing else reaches it here.
    if let Ok(value) = unsafe { value_mut::<Marked, u32>(changed) } {
        *value = 9;
    }
    assert_eq!(take::<Marked, u32>(changed), Ok(9));
    assert_eq!(take::<Marked, u32>(first), Ok(7));
    drop(call);
    // The copies went with the call they were handed in.
    // SAFETY: an entry of nothing is refused.
    assert!(unsafe { value::<Marked, u32>(first) }.is_err());
    // SAFETY: as above.
    assert!(unsafe { value::<Marked, u32>(changed) }.is_err());
}

#[test]
fn what_the_program_leaves_of_a_place_is_there_once_its_method_returns() {
    use crate::wire::island_values::{give, take};
    use crate::wire::lent_out::{lend, lend_island_value, lend_slice, lend_str};
    use crate::wire::{Decode, Encode, Input};
    use std::borrow::ToOwned;
    use std::boxed::Box;
    use std::string::String;
    use std::vec;
    let mut bytes = vec![1_u8, 2];
    let mut slots = [String::from("one"), String::from("two")];
    let mut text = String::from("loud");
    let mut held = 4_u32;
    let mut input = Vec::new();
    let mut left = Vec::new();
    {
        let lent = (
            lend(&mut bytes, &mut input, |left: &mut Input<'_>| {
                Vec::<u8>::decode(left)
            }),
            lend_slice(&mut slots, &mut input, |left: &mut Input<'_>| {
                Box::<[String]>::decode(left)
            }),
            lend_str(&mut text, &mut input),
            lend_island_value(&mut held, Plain, &mut input),
        );
        let (Ok(mut first), Ok(mut second), Ok(mut third), Ok(mut fourth)) = lent else {
            panic!("each place is lent");
        };
        // What the program was handed, and what it leaves.
        let mut handed = Input::new(&input);
        assert_eq!(Vec::<u8>::decode(&mut handed), Ok(vec![1, 2]));
        assert_eq!(
            Box::<[String]>::decode(&mut handed),
            Ok(Box::from(["one".to_owned(), "two".to_owned()]))
        );
        assert_eq!(Box::<str>::decode(&mut handed), Ok(Box::from("loud")));
        let entry = u64::decode(&mut handed);
        assert_eq!(entry.and_then(take::<Plain, u32>), Ok(4));
        assert_eq!(handed.finish(), Ok(()));
        let written = vec![3_u8, 4, 5]
            .encode(&mut left)
            .and_then(|()| ["new".to_owned(), "two".to_owned()][..].encode(&mut left))
            .and_then(|()| "LOUD".encode(&mut left))
            .and_then(|()| give(11_u32, Plain).encode(&mut left));
        assert!(written.is_ok());
        let mut left = Input::new(&left);
        assert_eq!(first.settle(&mut left), Ok(()));
        assert_eq!(second.settle(&mut left), Ok(()));
        assert_eq!(third.settle(&mut left), Ok(()));
        assert_eq!(fourth.settle(&mut left), Ok(()));
    }
    assert_eq!(bytes, [3, 4, 5]);
    assert_eq!(slots, ["new", "two"]);
    assert_eq!(text, "LOUD");
    assert_eq!(held, 11);
}
