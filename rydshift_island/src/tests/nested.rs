//! Shared allocations inside one another, with cells in them, whose parts go back to the program with
//! the last reference.

use std::cell::{Cell, RefCell};
use std::rc::{Rc, Weak};
use std::{string::String, vec::Vec};

use super::cells::{act, bytes, lent_cell, news, of};
use super::wire::decoded;
use crate::wire::lend::{Held, Lent};
use crate::wire::shared::{answer_counts, answer_hold, answer_upgrade, showing};
use crate::wire::{Decode, Encode, Fault, Forget, Give, Input, Malformed, TooLong};

/// The codec of a struct of one field, as the one a crate's shim generates.
macro_rules! crossing_as_its_field {
    ($named:ident, $field:ty) => {
        impl Encode for $named {
            fn encode(&self, output: &mut Vec<u8>) -> Result<(), TooLong> {
                self.0.encode(output)
            }
        }
        impl Give for $named {
            fn give(self, output: &mut Vec<u8>) -> Result<(), TooLong> {
                self.0.give(output)
            }
        }
        impl Decode for $named {
            fn decode(input: &mut Input<'_>) -> Result<Self, Malformed> {
                <$field>::decode(input).map($named)
            }
        }
        impl Forget for $named {
            fn forget(self) {
                self.0.forget();
            }
            fn walk(&self, walker: &mut crate::wire::cells::Walker) {
                walker.visit(&self.0);
            }
        }
    };
}

/// A value whose parts are its own allocation's, another's and a cell's.
struct Node {
    name: String,
    next: Option<Rc<Node>>,
    seen: Cell<u32>,
    parent: RefCell<Weak<Node>>,
}

impl Encode for Node {
    fn encode(&self, output: &mut Vec<u8>) -> Result<(), TooLong> {
        self.name.encode(output)?;
        self.next.encode(output)?;
        self.seen.encode(output)?;
        self.parent.encode(output)
    }
}

impl Give for Node {
    fn give(self, output: &mut Vec<u8>) -> Result<(), TooLong> {
        self.name.give(output)?;
        self.next.give(output)?;
        self.seen.give(output)?;
        self.parent.give(output)
    }
}

impl Decode for Node {
    fn decode(input: &mut Input<'_>) -> Result<Self, Malformed> {
        Ok(Node {
            name: Decode::decode(input)?,
            next: Decode::decode(input)?,
            seen: Decode::decode(input)?,
            parent: Decode::decode(input)?,
        })
    }
}

impl Forget for Node {
    fn forget(self) {
        self.name.forget();
        self.next.forget();
        self.seen.forget();
        self.parent.forget();
    }

    fn walk(&self, walker: &mut crate::wire::cells::Walker) {
        walker.visit(&self.name);
        walker.visit(&self.next);
        walker.visit(&self.seen);
        walker.visit(&self.parent);
    }
}

/// A strong reference handed over, with the references the program holds besides it.
fn handed(link: u64, strong: u64, weak: u64, value: Option<&[u8]>) -> Vec<u8> {
    let counts = bytes(&[&strong.to_le_bytes(), &weak.to_le_bytes()]);
    let written = value.map_or(Vec::from([0]), |value| bytes(&[&[1], value]));
    bytes(&[&link.to_le_bytes(), &[0], &written, &counts])
}

fn node(name: &str, next: &[u8], seen: &[u8], parent: &[u8]) -> Vec<u8> {
    bytes(&[&of(&String::from(name)), next, seen, parent])
}

fn release(link: u64) -> Result<Vec<u8>, Fault> {
    let mut output = Vec::new();
    answer_hold(&bytes(&[&link.to_le_bytes(), &[1, 1]]), &mut output)?;
    Ok(output)
}

fn counts(link: u64) -> Result<Vec<u8>, Fault> {
    let mut output = Vec::new();
    answer_counts(&link.to_le_bytes(), &mut output)?;
    Ok(output)
}

fn counted(strong: u64, weak: u64) -> Vec<u8> {
    bytes(&[&strong.to_le_bytes(), &weak.to_le_bytes()])
}

#[test]
fn a_cycle_of_allocations_is_shared_and_its_parts_go_back_with_the_last_reference()
-> Result<(), Fault> {
    let (outer, inner) = (2_001, 2_002);
    let dangling = lent_cell(62, &[0; 5]);
    // The inner one's parent is the outer, whose value is being read.
    let to_outer = bytes(&[&[1], &u64::to_le_bytes(outer), &[0], &[0], &counted(0, 0)]);
    let parent = lent_cell(64, &bytes(&[&0_i32.to_le_bytes(), &to_outer]));
    let child = node("child", &[0], &lent_cell(63, &of(&1_u32)), &parent);
    let child = bytes(&[&[1], &handed(inner, 0, 0, Some(&child))]);
    let root = node("root", &child, &lent_cell(61, &of(&5_u32)), &dangling);
    let held: Rc<Node> = decoded(&handed(outer, 1, 1, Some(&root)))?;
    assert_eq!((Rc::strong_count(&held), Rc::weak_count(&held)), (2, 2));
    let child = held.next.as_ref().map(Rc::clone).unwrap_or_default();
    assert_eq!(Rc::strong_count(&child), 2);
    assert!(
        child
            .parent
            .borrow()
            .upgrade()
            .is_some_and(|up| Rc::ptr_eq(&up, &held))
    );
    // Each cell in either is reached by its number.
    held.seen.set(6);
    child.seen.set(2);
    assert_eq!(act(61, 0, &[])?, bytes(&[&[1], &of(&6_u32)]));
    assert_eq!(act(63, 0, &[])?, bytes(&[&[1], &of(&2_u32)]));
    drop(child);
    // The program makes a reference of the inner one while its own copy counts none.
    let mut retained = Vec::new();
    answer_hold(&bytes(&[&u64::to_le_bytes(inner), &[0, 0]]), &mut retained)?;
    assert_eq!(counts(inner)?, counted(2, 0));
    assert_eq!(release(inner)?, [0]);
    drop(held);
    let parts = release(outer)?;
    assert_eq!(parts.first(), Some(&1));
    assert_eq!(counts(inner)?, counted(1, 0));
    // The weak one the program kept upgrades to nothing.
    let mut upgraded = Vec::new();
    answer_upgrade(&bytes(&[&u64::to_le_bytes(outer), &[1]]), &mut upgraded)?;
    assert_eq!(upgraded, [0]);
    assert_eq!(act(61, 0, &[])?, [0]);
    let child = release(inner)?;
    assert_eq!(child.first(), Some(&1));
    assert_eq!(counts(inner)?, counted(0, 0));
    Ok(())
}

#[test]
fn what_a_borrowed_cell_holds_is_lent_as_it_is() -> Result<(), Fault> {
    let held = Held::new();
    let link = 2_301;
    let counted_one = counted(0, 0);
    let reference = bytes(&[&u64::to_le_bytes(link), &[1, 1, 9], &counted_one]);
    let inner = lent_cell(84, &of(&1_u8));
    let outer = bytes(&[&1_i32.to_le_bytes(), &inner, &reference]);
    let input = lent_cell(85, &outer);
    let cell: &RefCell<(Cell<u8>, Rc<u8>)> = Lent::lend(&mut Input::new(&input), &held)?;
    cell.borrow().0.set(2);
    assert_eq!(act(84, 0, &[])?, [1, 2]);
    drop(held);
    // The program borrows it still, so each cell in it goes home, and it reads its own value.
    let expected = bytes(&[&84_u64.to_le_bytes(), &[2], &85_u64.to_le_bytes(), &[0, 0]]);
    assert_eq!(news()?, expected);
    assert_eq!(counts(link)?, counted(1, 0));
    Ok(())
}

#[test]
fn a_value_lent_as_it_is_becomes_the_islands_once_its_borrow_is_over() -> Result<(), Fault> {
    let held = Held::new();
    let (outer, link) = (2_311, 2_312);
    // The program borrows the cell, and holds a reference besides the one in it.
    let reference = bytes(&[&u64::to_le_bytes(link), &[1, 1, 9], &counted(1, 0)]);
    let inner = lent_cell(86, &of(&1_u8));
    let cell = lent_cell(87, &bytes(&[&1_i32.to_le_bytes(), &inner, &reference]));
    let handed = handed(outer, 0, 0, Some(&cell));
    let shared: Rc<RefCell<(Cell<u8>, Rc<u8>)>> = decoded(&handed)?;
    assert!(shared.try_borrow_mut().is_err());
    let mut output = Vec::new();
    answer_hold(&bytes(&[&link.to_le_bytes(), &[4, 0]]), &mut output)?;
    act(87, 5, &[])?;
    act(87, 8, &[])?;
    assert_eq!(act(86, 0, &[])?, [0]);
    assert_eq!(counts(link)?, counted(2, 0));
    // The island's own from then on, so dropping it lets go of the reference.
    *shared.borrow_mut() = (Cell::new(0), Rc::new(0));
    assert_eq!(counts(link)?, counted(1, 0));
    drop(held);
    assert_eq!(news()?, [0_u8; 0]);
    Ok(())
}

#[test]
fn a_borrow_the_program_leaked_is_never_over() -> Result<(), Fault> {
    let link = 2_321;
    let cell = lent_cell(
        88,
        &bytes(&[&0_i32.to_le_bytes(), &of(&String::from("held"))]),
    );
    let shared: Rc<RefCell<String>> = decoded(&handed(link, 1, 0, Some(&cell)))?;
    act(88, 6, &[])?;
    act(88, 2, &of(&String::from("left")))?;
    assert!(shared.try_borrow().is_err());
    // SAFETY: nothing borrows the cell: the one borrow of it is leaked.
    assert_eq!(unsafe { &*shared.as_ptr() }, "left");
    drop(shared);
    let parts = release(link)?;
    let expected = bytes(&[
        &[1],
        &0_u64.to_le_bytes(),
        &[0xFF],
        &of(&String::from("left")),
    ]);
    assert_eq!(parts, expected);
    Ok(())
}

#[test]
fn a_value_holds_strong_references_to_its_own_allocation() -> Result<(), Fault> {
    let link = 2_201;
    let itself = bytes(&[&[1], &handed(link, 0, 0, None)]);
    let cell = lent_cell(91, &bytes(&[&0_i32.to_le_bytes(), &itself]));
    let held: Rc<RefCell<Option<Own>>> = decoded(&handed(link, 1, 0, Some(&cell)))?;
    assert_eq!(Rc::strong_count(&held), 3);
    let own = held.borrow_mut().take();
    assert!(own.is_some_and(|own| Rc::ptr_eq(&own.0, &held)));
    assert_eq!(counts(link)?, counted(2, 0));

    let slice = 2_202;
    let itself = bytes(&[&[1], &handed(slice, 0, 0, None)]);
    let cells = bytes(&[
        &2_u32.to_le_bytes(),
        &lent_cell(92, &bytes(&[&0_i32.to_le_bytes(), &itself])),
        &lent_cell(93, &[0; 5]),
    ]);
    let held: Rc<[RefCell<Option<OwnSlice>>]> = decoded(&handed(slice, 1, 0, Some(&cells)))?;
    assert_eq!(Rc::strong_count(&held), 3);
    let own = held.first().and_then(|first| first.borrow_mut().take());
    assert!(own.is_some_and(|own| Rc::ptr_eq(&own.0, &held)));
    Ok(())
}

/// A reference to the allocation that holds it.
struct Own(Rc<RefCell<Option<Own>>>);

/// The same of a slice.
struct OwnSlice(Rc<[RefCell<Option<OwnSlice>>]>);

crossing_as_its_field!(Own, Rc<RefCell<Option<Own>>>);
crossing_as_its_field!(OwnSlice, Rc<[RefCell<Option<OwnSlice>>]>);

impl Default for Node {
    fn default() -> Self {
        Node {
            name: String::new(),
            next: None,
            seen: Cell::new(0),
            parent: RefCell::new(Weak::new()),
        }
    }
}

#[test]
fn what_is_shown_numbers_its_cells_and_counts_none_of_its_references() -> Result<(), Fault> {
    let inner = Rc::new(Node::default());
    let outer = Node {
        next: Some(Rc::clone(&inner)),
        ..Node::default()
    };
    let mut output = Vec::new();
    showing(|| outer.encode(&mut output))?;
    assert_eq!(Rc::strong_count(&inner), 2);
    let mut again = Vec::new();
    showing(|| outer.encode(&mut again))?;
    assert_eq!(output, again);
    Ok(())
}

/// Says nothing as it drops, but must never be dropped by the island.
struct Guarded(u8);

impl Drop for Guarded {
    fn drop(&mut self) {
        assert_eq!(self.0, 0, "the program's destructor ran in the island");
    }
}

impl Encode for Guarded {
    fn encode(&self, output: &mut Vec<u8>) -> Result<(), TooLong> {
        self.0.encode(output)
    }
}

impl Give for Guarded {
    fn give(self, output: &mut Vec<u8>) -> Result<(), TooLong> {
        let written = self.0.encode(output);
        self.forget();
        written
    }
}

impl Decode for Guarded {
    fn decode(input: &mut Input<'_>) -> Result<Self, Malformed> {
        Decode::decode(input).map(Guarded)
    }
}

impl Forget for Guarded {
    fn forget(self) {
        std::mem::forget(self);
    }
}

#[test]
fn a_slice_with_destructors_goes_back_to_the_program_without_running_one() -> Result<(), Fault> {
    let link = 2_101;
    let elements = bytes(&[&2_u32.to_le_bytes(), &[1, 2]]);
    let held: Rc<[Guarded]> = decoded(&handed(link, 1, 0, Some(&elements)))?;
    let again: Rc<[Guarded]> = decoded(&handed(link, 0, 0, None))?;
    assert!(Rc::ptr_eq(&held, &again));
    again.forget();
    held.forget();
    assert_eq!(release(link)?, [0]);
    assert_eq!(release(link)?, bytes(&[&[1], &elements]));
    Ok(())
}
