//! The deprecated `description` and `cause` of an error, which cross as the program's code
//! calls them: of an error of the host's, through the host, and of one the island keeps,
//! through the support's exports.

#![expect(
    deprecated,
    reason = "what these tests hold is how the deprecated methods cross"
)]

use std::io::{self, ErrorKind};
use std::{borrow::ToOwned, string::ToString, vec, vec::Vec};

use super::io::{Payload, describe, given, host, kept_at, released, tagged, text};
use super::wire::decoded;
use crate::wire::error;
use crate::wire::{Decode, Input, Malformed};

#[test]
fn an_error_of_the_hosts_is_described_and_caused_as_the_host_says() {
    host(61, "outer", "Outer", 62);
    host(62, "inner", "Inner", 0);
    host(63, "other", "Other", 0);
    let defaulted = decoded::<io::Error>(&tagged(4, &[&text("Other"), &61_u64.to_le_bytes()]));
    let Ok(defaulted) = defaulted else {
        panic!("{defaulted:?}");
    };
    let payload = defaulted.get_ref();
    assert_eq!(
        payload.map(|payload| payload.description().to_owned()),
        Some("description() is deprecated; use Display".to_owned())
    );
    assert_eq!(
        payload
            .and_then(|payload| payload.cause())
            .map(|cause| cause.to_string()),
        Some("inner".to_owned())
    );
    drop(defaulted);
    released();
    // Its own, the cause apart from the source.
    describe(61, "an outer error", 63);
    let own = decoded::<io::Error>(&tagged(4, &[&text("Other"), &61_u64.to_le_bytes()]));
    let Ok(own) = own else {
        panic!("{own:?}");
    };
    let payload = own.get_ref();
    assert_eq!(
        payload.map(|payload| payload.description().to_owned()),
        Some("an outer error".to_owned())
    );
    assert_eq!(
        payload
            .and_then(|payload| payload.cause())
            .map(|cause| cause.to_string()),
        Some("other".to_owned())
    );
    drop(own);
    // The error it owned, then the cause it was lent.
    assert_eq!(released(), vec![(61, true), (63, false)]);
}

#[test]
fn an_error_the_island_keeps_is_described_and_caused_through_its_exports() -> Result<(), Malformed>
{
    let given = given(io::Error::new(ErrorKind::NotFound, Payload("gone")));
    let (address, _, _) = kept_at(&given);
    let mut output = Vec::new();
    error::answer_description(&address.0.to_le_bytes(), &mut output)
        .map_err(|_| Malformed::Moved)?;
    assert_eq!(output, text("description() is deprecated; use Display"));
    output.clear();
    error::answer_cause(&address.0.to_le_bytes(), &mut output).map_err(|_| Malformed::Moved)?;
    let mut input = Input::new(&output);
    assert_eq!(u8::decode(&mut input)?, 1);
    let (cause, _, _) = kept_at(&output);
    assert_eq!(
        // SAFETY: the cause borrows from the payload, which is still kept.
        unsafe { error::with(cause, |error| error.to_string()) },
        Ok("below".to_owned())
    );
    // SAFETY: the host lets go of the cause, then of the error, which it was given.
    unsafe {
        error::release(cause);
        error::release(address);
    }
    Ok(())
}
