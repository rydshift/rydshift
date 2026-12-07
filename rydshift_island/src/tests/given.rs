//! What the island gives back that holds an error: a reference to one, which keeps its payload
//! where it is, and a container of them, which gives each as an error given back is.

use std::io::{self, ErrorKind};
use std::{borrow::ToOwned, collections::BTreeMap, string::ToString};
use std::{format, string::String, vec, vec::Vec};

use super::io::{Payload, given, host, kept_at, released, tagged, text};
use super::wire::{decoded, encoded};
use crate::wire::error::{self, Kept};
use crate::wire::handle;
use crate::wire::io::lending;
use crate::wire::{Give, Malformed};

fn give(value: impl Give) -> Vec<u8> {
    let mut output = Vec::new();
    assert_eq!(value.give(&mut output), Ok(()));
    output
}

#[test]
fn a_reference_to_an_error_keeps_its_payload_where_it_is() -> Result<(), Malformed> {
    let error = io::Error::new(ErrorKind::NotFound, Payload("here"));
    let bytes = encoded(&error).unwrap_or_default();
    assert_eq!(bytes.get(..1), Some(&[6_u8][..]));
    let (address, size, align) = kept_at(&bytes);
    assert_eq!((size, align), (size_of::<Payload>(), align_of::<Payload>()));
    assert_eq!(
        // SAFETY: `error` outlives the reference the host holds.
        unsafe { error::with(address, |payload| payload.to_string()) },
        Ok("here".to_owned())
    );
    // SAFETY: the host lets go of the reference, and the error is still the island's.
    unsafe { handle::release::<Kept>(address) };
    assert_eq!(error.to_string(), "here");

    // The host's own payload is read by its handle, which the island keeps.
    host(51, "hosted", "Hosted", 0);
    let read = decoded::<io::Error>(&tagged(4, &[&text("Other"), &51_u64.to_le_bytes()]))?;
    assert_eq!(
        encoded(&read).unwrap_or_default(),
        tagged(7, &[&text("Other"), &51_u64.to_le_bytes()])
    );
    assert_eq!(released(), vec![]);
    drop(read);
    assert_eq!(released(), vec![(51, true)]);
    Ok(())
}

#[test]
fn a_reference_to_an_error_lent_for_the_call_is_to_what_the_host_keeps() -> Result<(), Malformed> {
    let kept = given(io::Error::new(ErrorKind::NotFound, Payload("kept")));
    let (kept, _, _) = kept_at(&kept);
    let lent =
        lending(|| decoded::<io::Error>(&tagged(5, &[&text("NotFound"), &kept.0.to_le_bytes()])))?;
    let (shown, size, _) = kept_at(&encoded(&lent).unwrap_or_default());
    assert_ne!(shown, kept);
    assert_eq!(size, size_of::<Payload>());
    // What was lent for the call is gone; what the reference is to is not.
    drop(lent);
    assert_eq!(
        // SAFETY: the host still keeps the payload the reference is to.
        unsafe { error::with(shown, |payload| format!("{payload:?}")) },
        Ok("Payload(\"kept\")".to_owned())
    );
    // SAFETY: the host lets go of both.
    unsafe {
        handle::release::<Kept>(shown);
        error::release(kept);
    }
    Ok(())
}

#[test]
fn what_holds_errors_gives_each_as_an_error_is_given() {
    let some = give(Some(io::Error::from_raw_os_error(2)));
    assert_eq!(some, [vec![1], tagged(0, &[&2_i32.to_le_bytes()])].concat());

    let mut map = BTreeMap::new();
    map.insert(3_u8, io::Error::other(Payload("mapped")));
    let bytes = give(map);
    assert_eq!(bytes.get(..6), Some(&[1, 0, 0, 0, 3, 5][..]));
    let (address, _, _) = kept_at(&bytes);
    assert_eq!(
        // SAFETY: the island keeps the payload of the error it gave back.
        unsafe { error::with(address, |payload| payload.to_string()) },
        Ok("mapped".to_owned())
    );
    // SAFETY: the host lets go of it.
    unsafe { error::release(address) };

    let errors = give(vec![
        io::Error::from(ErrorKind::TimedOut),
        io::Error::from_raw_os_error(4),
    ]);
    assert_eq!(
        errors.get(..4 + 1 + 12),
        Some(&[vec![2, 0, 0, 0], tagged(1, &[&text("TimedOut")]),].concat()[..])
    );
}

#[test]
fn a_reference_to_text_that_is_not_utf8_copies_its_bytes() {
    let Err(error) = String::from_utf8(vec![b'a', 0xFF]) else {
        panic!("0xFF is not UTF-8");
    };
    assert_eq!(encoded(&error).unwrap_or_default(), give(error));
}
