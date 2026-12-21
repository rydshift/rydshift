//! A payload of an `io::Error` that crosses as its value, both ways, and what the island lets go
//! of without the program's destructors: a payload of a type the tests' table holds, which says
//! as it drops, and a host that holds that type where the tests say it does.

use std::cell::{Cell, RefCell};
use std::fmt;
use std::io;
use std::mem::ManuallyDrop;
use std::{borrow::ToOwned, error::Error, string::ToString};
use std::{boxed::Box, string::String, thread_local, vec, vec::Vec};

use super::io::{given, kept_at, released, tagged, text};
use super::lend::lent;
use super::wire::decoded;
use crate::wire::error;
use crate::wire::lend::{Held, Lent};
use crate::wire::payload::Payload;
use crate::wire::{Decode, Forget, Give, Input, Malformed, TooLong};

/// The identity the tests' table knows `Tracked` by.
const TRACKED: &str = "000000000000000000000000000000aa";

thread_local! {
    static DROPPED: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
    static KNOWN: Cell<bool> = const { Cell::new(false) };
}

/// A payload of the program's type, which says as it drops.
#[derive(Debug)]
pub(super) struct Tracked(String);

impl fmt::Display for Tracked {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.0)
    }
}

impl Error for Tracked {}

impl Drop for Tracked {
    fn drop(&mut self) {
        DROPPED.with(|dropped| dropped.borrow_mut().push(self.0.clone()));
    }
}

impl Decode for Tracked {
    fn decode(input: &mut Input<'_>) -> Result<Self, Malformed> {
        String::decode(input).map(Tracked)
    }
}

impl<'held> Lent<'held> for Tracked {
    fn lend(input: &mut Input<'_>, _held: &'held Held) -> Result<Self, Malformed> {
        Self::decode(input)
    }
}

/// As the shim writes it: the field moved out, and the value's own `Drop` never run.
impl Give for Tracked {
    fn give(self, output: &mut Vec<u8>) -> Result<(), TooLong> {
        let value = ManuallyDrop::new(self);
        // SAFETY: the field is read once, and the value is never used or dropped again.
        unsafe { std::ptr::read(&value.0) }.give(output)
    }
}

impl Forget for Tracked {
    fn forget(self) {
        let value = ManuallyDrop::new(self);
        // SAFETY: as for `give`.
        unsafe { std::ptr::read(&value.0) }.forget();
    }
}

/// The tests' table, as the shim writes a crate's.
pub static PAYLOADS: &[Payload] = &[Payload {
    identity: TRACKED,
    is: |payload| payload.is::<Tracked>(),
    decode: |input| Ok(Box::new(Tracked::decode(input)?)),
    give: |payload, output| {
        payload
            .downcast::<Tracked>()
            .map(|value| value.give(output))
    },
    forget: |payload| payload.downcast::<Tracked>().map(|value| value.forget()),
}];

#[unsafe(no_mangle)]
extern "C" fn rydshift_payload_known(identity: *const u8, length: usize) -> u32 {
    // SAFETY: the island hands the bytes of an identity it holds for the call.
    let identity = unsafe { std::slice::from_raw_parts(identity, length) };
    u32::from(identity == TRACKED.as_bytes() && KNOWN.get())
}

fn dropped() -> Vec<String> {
    DROPPED.with(|dropped| dropped.borrow_mut().drain(..).collect())
}

/// A `String` as the codec writes it: its text, then its capacity.
fn owned(name: &str) -> Vec<u8> {
    let mut bytes = text(name);
    bytes.extend(u64::try_from(name.len()).unwrap_or(u64::MAX).to_le_bytes());
    bytes
}

/// An error with a payload the host writes as its value: its kind, the handle it holds the
/// payload by, the identity of the payload's type and the payload's bytes.
fn as_its_value(handle: u64, identity: &str, name: &str) -> Vec<u8> {
    let value = owned(name);
    let length = u32::try_from(value.len()).unwrap_or(u32::MAX).to_le_bytes();
    tagged(
        8,
        &[
            &text("Other"),
            &handle.to_le_bytes(),
            &text(identity),
            &length,
            &value,
        ],
    )
}

#[test]
fn a_payload_given_as_its_value_is_the_islands_own_of_the_programs_type() -> Result<(), Malformed> {
    let error: io::Error = decoded(&as_its_value(3, TRACKED, "moved"))?;
    assert!(
        error
            .get_ref()
            .is_some_and(|payload| payload.is::<Tracked>())
    );
    assert_eq!(error.to_string(), "moved");
    // The host's handle is let go of without its payload, which moved.
    assert_eq!(released(), vec![(3, false)]);
    drop(error);
    assert_eq!(dropped(), ["moved"]);
    Ok(())
}

#[test]
fn a_payload_lent_as_its_value_is_a_copy_let_go_of_without_its_destructor() -> Result<(), Malformed>
{
    let held = Held::new();
    let borrowed: &io::Error = lent(&as_its_value(4, TRACKED, "lent"), &held)?;
    assert!(
        borrowed
            .get_ref()
            .is_some_and(|payload| payload.is::<Tracked>())
    );
    assert_eq!(released(), vec![(4, false)]);
    drop(held);
    assert_eq!(dropped(), Vec::<String>::new());
    Ok(())
}

#[test]
fn a_reference_to_an_error_whose_payload_was_lent_as_its_value_names_the_hosts()
-> Result<(), Malformed> {
    let held = Held::new();
    let borrowed: &io::Error = lent(&as_its_value(7, TRACKED, "shown"), &held)?;
    let mut answer = Vec::new();
    assert_eq!(borrowed.give(&mut answer), Ok(()));
    // The host reads its own payload by the handle it lent it by, not the copy the call let go of.
    assert_eq!(answer, tagged(7, &[&text("Other"), &7_u64.to_le_bytes()]));
    assert_eq!(released(), vec![(7, false)]);
    drop(held);
    assert_eq!(dropped(), Vec::<String>::new());
    Ok(())
}

#[test]
fn a_payload_of_a_type_the_island_does_not_hold_stays_the_hosts() -> Result<(), Malformed> {
    let unknown = "000000000000000000000000000000bb";
    let error: io::Error = decoded(&as_its_value(5, unknown, "elsewhere"))?;
    assert!(
        error
            .get_ref()
            .is_some_and(|payload| !payload.is::<Tracked>())
    );
    assert_eq!(released(), vec![]);
    drop(error);
    assert_eq!(released(), vec![(5, true)]);
    let held = Held::new();
    let _: &io::Error = lent(&as_its_value(6, unknown, "lent"), &held)?;
    drop(held);
    assert_eq!(released(), vec![(6, false)]);
    Ok(())
}

#[test]
fn a_payload_given_back_moves_to_a_program_that_holds_its_type() {
    KNOWN.set(true);
    let written = given(io::Error::other(Tracked("back".to_owned())));
    KNOWN.set(false);
    assert_eq!(
        written,
        tagged(8, &[&text("Other"), &text(TRACKED), &owned("back")])
    );
    // Moved, it is the program's to drop.
    assert_eq!(dropped(), Vec::<String>::new());
}

#[test]
fn a_payload_given_back_to_a_program_without_its_type_stays_in_the_island() {
    let written = given(io::Error::other(Tracked("kept".to_owned())));
    assert_eq!(written.first(), Some(&5));
    let (kept, _, _) = kept_at(&written);
    assert_eq!(dropped(), Vec::<String>::new());
    // SAFETY: the host lets go of the payload it holds.
    unsafe { error::release(kept) };
    assert_eq!(dropped(), ["kept"]);
}

#[test]
fn lent_copies_are_let_go_of_without_destructors_at_any_depth() -> Result<(), Malformed> {
    let mut bytes = 2_u32.to_le_bytes().to_vec();
    bytes.extend(owned("first"));
    bytes.extend(owned("second"));
    let held = Held::new();
    let _: &[Tracked] = lent(&bytes, &held)?;
    let _: &Option<Tracked> = lent(&[&[1][..], &owned("held")].concat(), &held)?;
    drop(held);
    assert_eq!(dropped(), Vec::<String>::new());
    // What is read to own runs its destructor as it drops, as the program's own does.
    drop(decoded::<Tracked>(&owned("owned"))?);
    assert_eq!(dropped(), ["owned"]);
    Ok(())
}
