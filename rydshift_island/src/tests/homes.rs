//! Values the island keeps inside what the program lends it or shares with it: each is one value,
//! which the program's address leads to wherever it is.

use std::cell::Cell;
use std::io::{self, ErrorKind};
use std::rc::Rc;
use std::{string::ToString, vec, vec::Vec};

use super::io::{Payload, given, kept_at, tagged, text};
use super::wire::{decoded, encoded};
use crate::wire::cells::Walker;
use crate::wire::forget::Forget;
use crate::wire::handle::{self, Address, Inside, borrow, give, show};
use crate::wire::homes::Out;
use crate::wire::lend::{Held, Lent};
use crate::wire::shared::answer_hold;
use crate::wire::{Decode, Encode, Give, Input, Malformed, TooLong, error};

/// The codec the compiler writes for a type whose values the island keeps.
macro_rules! kept {
    ($kept:ty, $inside:ident, $walked:ident) => {
        impl Encode for $kept {
            fn encode(&self, output: &mut Vec<u8>) -> Result<(), TooLong> {
                show(self).encode(output)
            }
        }

        impl Give for $kept {
            fn give(self, output: &mut Vec<u8>) -> Result<(), TooLong> {
                give(self).encode(output)
            }
        }

        impl Decode for $kept {
            fn decode(input: &mut Input<'_>) -> Result<Self, Malformed> {
                let address = Address::decode(input)?;
                // SAFETY: each test hands over an address given for the type, as it lends it.
                Ok(unsafe { handle::read(address, input, Inside::$inside) })
            }

            fn kept(input: &Input<'_>) -> Option<*const Self> {
                handle::shared(input)
            }
        }

        impl Forget for $kept {
            fn forget(self) {
                std::mem::forget(self);
            }

            fn walk(&self, walker: &mut Walker) {
                walker.$walked(self);
            }
        }

        impl<'held> Lent<'held> for $kept {
            fn lend(input: &mut Input<'_>, _held: &'held Held) -> Result<Self, Malformed> {
                Self::decode(input)
            }
        }
    };
}

/// A value nothing changes through a shared reference, which counts its drops.
struct Still(u32, Rc<Cell<u32>>);

impl Drop for Still {
    fn drop(&mut self) {
        self.1.set(self.1.get() + 1);
    }
}

/// One that changes through a shared reference.
struct Tally(Cell<u32>, Rc<Cell<u32>>);

impl Drop for Tally {
    fn drop(&mut self) {
        self.1.set(self.1.get() + 1);
    }
}

kept!(Still, Frozen, named);
kept!(Tally, Changing, kept);

/// What the program writes as it first hands over its one strong reference to what `value` is
/// written as, under `link`.
fn shared(link: u64, strong: u64, value: &[u8]) -> Vec<u8> {
    let counts = [strong.to_le_bytes(), 0_u64.to_le_bytes()].concat();
    [&link.to_le_bytes()[..], &[0, 1], value, &counts].concat()
}

/// What the island gives back as the program lets go of the last strong reference of `link`.
fn parts_back(link: u64) -> Vec<u8> {
    let mut output = Vec::new();
    let asked = [&link.to_le_bytes()[..], &[1, 1]].concat();
    assert!(answer_hold(&asked, &mut output).is_ok());
    assert_eq!(output.first(), Some(&1));
    output.split_off(1)
}

#[test]
fn an_allocation_is_made_where_the_value_the_island_keeps_is() -> Result<(), Malformed> {
    let drops = Rc::new(Cell::new(0));
    let address = give(Still(7, Rc::clone(&drops)));
    let link = 4_001;
    let held: Rc<Still> = decoded(&shared(link, 1, &encoded(&address).unwrap_or_default()))?;
    assert_eq!(held.0, 7);
    assert_eq!(Rc::as_ptr(&held).addr(), address.0);
    assert_eq!((Rc::strong_count(&held), Rc::weak_count(&held)), (2, 0));
    drop(held);
    assert_eq!(drops.get(), 0);
    let back = decoded::<Still>(&parts_back(link))?;
    assert_eq!((back.0, drops.get()), (7, 0));
    drop(back);
    assert_eq!(drops.get(), 1);
    Ok(())
}

#[test]
fn a_value_that_changes_is_where_it_is_lent_and_goes_home_changed() -> Result<(), Malformed> {
    let drops = Rc::new(Cell::new(0));
    let [first, second] = [1, 2].map(|count| give(Tally(Cell::new(count), Rc::clone(&drops))));
    let bytes = [
        vec![2, 0, 0, 0],
        encoded(&first).unwrap_or_default(),
        encoded(&second).unwrap_or_default(),
    ]
    .concat();
    let held = Held::new();
    let tallies: &[Tally] = Lent::lend(&mut Input::new(&bytes), &held)?;
    let [one, two] = tallies else {
        panic!("two were lent");
    };
    two.0.set(20);
    // SAFETY: the host lends the value by its address, which leads to where it is.
    let reached: &Tally = unsafe { borrow(second) };
    assert!(std::ptr::eq(reached, two));
    reached.0.set(reached.0.get() + 1);
    assert_eq!(two.0.get(), 21);
    // What is shown of it is where the host holds it.
    assert_eq!(show(one).address, first);
    // Lent again while it is, it is the one lent already.
    let inner = Held::new();
    let again: &[Tally] = Lent::lend(&mut Input::new(&bytes), &inner)?;
    assert!(std::ptr::eq(again, tallies));
    drop(inner);
    two.0.set(two.0.get() + 1);
    drop(held);
    assert_eq!(drops.get(), 0);
    // SAFETY: each is the host's again, given up once.
    let [first, second] = [first, second].map(|address| unsafe { handle::take::<Tally>(address) });
    assert_eq!((first.0.get(), second.0.get()), (1, 22));
    drop((first, second));
    assert_eq!(drops.get(), 2);
    Ok(())
}

#[test]
fn what_a_shared_value_holds_is_the_islands_until_it_comes_back() -> Result<(), Malformed> {
    let drops = Rc::new(Cell::new(0));
    let still = give(Still(3, Rc::clone(&drops)));
    let tally = give(Tally(Cell::new(4), Rc::clone(&drops)));
    let value = [
        encoded(&still).unwrap_or_default(),
        encoded(&tally).unwrap_or_default(),
    ]
    .concat();
    let link = 4_002;
    let held: Rc<(Still, Tally)> = decoded(&shared(link, 1, &value))?;
    held.1.0.set(5);
    // SAFETY: the host reads its copy of what it shares, by the addresses it has.
    unsafe {
        assert_eq!(borrow::<Still>(still).0, 3);
        assert_eq!(borrow::<Tally>(tally).0.get(), 5);
    }
    drop(held);
    let back = decoded::<(Still, Tally)>(&parts_back(link))?;
    assert_eq!((back.0.0, back.1.0.get(), drops.get()), (3, 5, 0));
    drop(back);
    assert_eq!(drops.get(), 2);
    Ok(())
}

#[test]
fn the_last_reference_the_island_lets_go_of_drops_what_it_keeps() -> Result<(), Malformed> {
    let drops = Rc::new(Cell::new(0));
    let still = encoded(&give(Still(3, Rc::clone(&drops)))).unwrap_or_default();
    let held: Rc<(Still, u8)> = decoded(&shared(4_003, 0, &[still, vec![9]].concat()))?;
    assert_eq!((held.0.0, held.1), (3, 9));
    drop(held);
    assert_eq!(drops.get(), 1);
    Ok(())
}

#[test]
fn an_error_in_a_shared_value_is_the_error_it_was() -> Result<(), Malformed> {
    let error = given(io::Error::new(ErrorKind::NotFound, Payload("shared")));
    let (address, _, _) = kept_at(&error);
    let value = tagged(5, &[&text("NotFound"), &address.0.to_le_bytes()]);
    let link = 4_004;
    let held: Rc<io::Error> = decoded(&shared(link, 1, &value))?;
    assert!(
        held.get_ref()
            .is_some_and(|payload| payload.is::<Payload>())
    );
    assert_eq!(
        // SAFETY: the host reads its copy, whose payload is the same.
        unsafe { error::with(address, |payload| payload.to_string()) },
        Ok("shared".into())
    );
    drop(held);
    let back = parts_back(link);
    let (moved, _, _) = kept_at(&back);
    assert_eq!(
        // SAFETY: the host was given the error back.
        unsafe { error::take(moved) }.map(|error| error.to_string()),
        Ok("shared".into())
    );
    Ok(())
}

#[test]
fn an_answer_names_what_it_refers_to_where_the_program_holds_it() -> Result<(), Malformed> {
    let drops = Rc::new(Cell::new(0));
    let still = give(Still(3, Rc::clone(&drops)));
    let tally = give(Tally(Cell::new(4), Rc::clone(&drops)));
    let bytes = [
        encoded(&still).unwrap_or_default(),
        encoded(&tally).unwrap_or_default(),
    ]
    .concat();
    let held = Held::answered();
    let pair: &(Still, Tally) = Lent::lend(&mut Input::new(&bytes), &held)?;
    pair.1.0.set(5);
    assert_eq!(encoded(pair), Ok(bytes));
    assert_eq!(show(&pair.0).address, still);
    drop(held);
    // SAFETY: each is the host's again, given up once.
    unsafe {
        assert_eq!(handle::take::<Still>(still).0, 3);
        assert_eq!(handle::take::<Tally>(tally).0.get(), 5);
    }
    assert_eq!(drops.get(), 2);
    Ok(())
}

#[test]
fn an_outer_frame_reaches_a_value_away_from_home_in_each_call_out() -> Result<(), Malformed> {
    let drops = Rc::new(Cell::new(0));
    let tally = give(Tally(Cell::new(1), Rc::clone(&drops)));
    // SAFETY: an outer frame is lent the value by its address, for the whole test.
    let outer: &Tally = unsafe { borrow(tally) };
    let bytes = [vec![1, 0, 0, 0], encoded(&tally).unwrap_or_default()].concat();
    let held = Held::new();
    let tallies: &[Tally] = Lent::lend(&mut Input::new(&bytes), &held)?;
    let [inner] = tallies else {
        panic!("one was lent");
    };
    assert!(!std::ptr::eq(inner, outer));
    inner.0.set(2);
    {
        let _out = Out::begin();
        assert_eq!(outer.0.get(), 2);
        outer.0.set(3);
        {
            // A call out within a call of the island's own the program made meanwhile.
            let _nested = Out::begin();
            outer.0.set(outer.0.get() + 1);
        }
        // SAFETY: the program reaches it by its address, which leads home meanwhile.
        assert!(std::ptr::eq(unsafe { borrow::<Tally>(tally) }, outer));
    }
    assert_eq!(inner.0.get(), 4);
    inner.0.set(5);
    drop(held);
    assert_eq!(outer.0.get(), 5);
    // SAFETY: the value is the host's again, given up once.
    drop(unsafe { handle::take::<Tally>(tally) });
    assert_eq!(drops.get(), 1);
    Ok(())
}
