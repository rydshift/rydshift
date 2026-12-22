//! The payload of an `io::Error` that crosses as its value: one of a struct or an enum of the
//! crate's that the program and the island both hold, which each side knows by rustc's identity
//! of its type. It moves with the error, as Rust's payload does, so the side that holds the error
//! holds the payload as the very type the program made: `downcast` and `is` find it there. Lent
//! for a call, the island holds a copy, which it lets go of without the program's destructors.
//!
//! The codec of the type's module writes how each is read, given back and let go of, and exports
//! them by name, which the crate's table in `__rydshift_payloads` declares: a module's codec may
//! name a type no path from the root reaches.

use crate::__rydshift_extern_core::{mem, ptr};
use crate::__rydshift_extern_std::error::Error;
use crate::__rydshift_extern_std::sync::{Mutex, PoisonError};
use crate::__rydshift_extern_std::{boxed::Box, vec::Vec};

use super::cells::adopted::{self, Lent};
use super::error::HostError;
use super::{Decode, Encode, Handing, Input, Malformed, TooLong};

/// A payload as an `io::Error` holds it.
pub type Boxed = Box<dyn Error + Send + Sync>;

/// What giving back a payload comes to: written, too long to write, or handed back where it is
/// not of the type.
pub type Given = Result<Result<(), TooLong>, Boxed>;

/// How the island reads, gives back and lets go of a payload of one type of the crate's.
pub struct Payload {
    /// rustc's identity of the type in the program, as hexadecimal digits.
    pub identity: &'static str,
    /// Whether `payload` is of the type.
    pub is: fn(&(dyn Error + 'static)) -> bool,
    pub decode: fn(&mut Input<'_>) -> Result<Boxed, Malformed>,
    /// Writes `payload`, moved, where it is of the type; hands it back where it is not.
    pub give: fn(Boxed, &mut Vec<u8>) -> Given,
    /// Lets go of `payload`, a copy, without its destructors where it is of the type; hands it
    /// back where it is not.
    pub forget: fn(Boxed) -> Result<(), Boxed>,
}

#[cfg(target_family = "wasm")]
#[link(wasm_import_module = "rydshift")]
unsafe extern "C" {
    #[link_name = "payload_known"]
    fn host_payload_known(identity: *const u8, length: usize) -> u32;
}

#[cfg(not(target_family = "wasm"))]
unsafe extern "C" {
    #[link_name = "rydshift_payload_known"]
    fn host_payload_known(identity: *const u8, length: usize) -> u32;
}

/// Whether the program can hold a payload of the type `identity` names as its value.
fn known(identity: &str) -> bool {
    // SAFETY: the host reads the identity's bytes for the call alone.
    unsafe { host_payload_known(identity.as_ptr(), identity.len()) != 0 }
}

/// Where each copy of a payload of the program's lent for a call lies, with the handle the
/// program lent it by, which a reference the island gives back to its error names it by. A
/// cell's copy may be kept on another thread than the one that read it.
static LENT: Mutex<Vec<(usize, u64)>> = Mutex::new(Vec::new());

fn with_lent<Answer>(body: impl FnOnce(&mut Vec<(usize, u64)>) -> Answer) -> Answer {
    body(&mut LENT.lock().unwrap_or_else(PoisonError::into_inner))
}

/// Where `payload` lies, where it takes room: one that takes none lies nowhere it can be told by.
fn lying(payload: &(dyn Error + 'static)) -> Option<usize> {
    (mem::size_of_val(payload) > 0).then(|| ptr::from_ref(payload).cast::<()>().addr())
}

/// The handle the program lent the payload `payload` is a copy of, where it is one.
pub(super) fn lent_handle(payload: &(dyn Error + 'static)) -> Option<u64> {
    let at = lying(payload)?;
    with_lent(|lent| {
        lent.iter()
            .rev()
            .find_map(|(lies, handle)| (*lies == at).then_some(*handle))
    })
}

/// The copy at `at` is no longer one of what the program lent: it is let go of, or kept as the
/// island's own in a cell.
pub(super) fn unlent(at: usize) {
    with_lent(|lent| {
        if let Some(index) = lent.iter().rposition(|(lies, _)| *lies == at) {
            lent.swap_remove(index);
        }
    });
}

/// The payloads of the crate's types.
fn payloads() -> &'static [Payload] {
    crate::__rydshift_payloads::PAYLOADS
}

/// Reads what follows the kind of a payload the host wrote as its value: the handle the host
/// holds it by, the identity of its type, and its value, which the island reads where it holds
/// the type and otherwise holds the host's by its handle. The host lets go of the handle of one
/// read as its value: given, it moved; lent, the island holds a copy and the payload stays the
/// program's.
pub(super) fn read(input: &mut Input<'_>, lending: bool) -> Result<Boxed, Malformed> {
    let handle = u64::decode(input)?;
    let identity = super::io::text(input)?;
    let length = input.length()?;
    let bytes = input.take(length)?;
    let Some(payload) = payloads()
        .iter()
        .find(|payload| payload.identity == identity)
    else {
        if input.handing() == Handing::Borrowed {
            adopted::noted(Lent::Handle(handle));
        }
        return Ok(if lending {
            Box::new(HostError::lent(handle))
        } else {
            Box::new(HostError::new(handle))
        });
    };
    let mut value = Input::continued(bytes, input.handed());
    let read = (payload.decode)(&mut value)?;
    value.finish()?;
    drop(HostError::lent(handle));
    if let Some(at) = lending.then(|| lying(&*read)).flatten() {
        with_lent(|lent| lent.push((at, handle)));
        if input.handing() == Handing::Borrowed {
            adopted::noted(Lent::Copy(at));
        }
    }
    Ok(read)
}

/// Writes `payload` as its value, moved, where it is of a type of the crate's the program can
/// hold as its value: the identity of its type, then its value. Hands it back where it is not.
pub(super) fn give(payload: Boxed, output: &mut Vec<u8>) -> Given {
    let Some(found) = payloads()
        .iter()
        .find(|found| (found.is)(&*payload) && known(found.identity))
    else {
        return Err(payload);
    };
    if let Err(too_long) = found.identity.encode(output) {
        return Ok(Err(too_long));
    }
    (found.give)(payload, output)
}

/// Lets go of `payload`, a copy of the program's lent for a call, without its destructors where
/// it is of a type of the crate's; any other is the island's own handle or text, dropped.
pub(super) fn forget(payload: Boxed) {
    if let Some(at) = lying(&*payload) {
        unlent(at);
    }
    let mut left = payload;
    for found in payloads() {
        match (found.forget)(left) {
            Ok(()) => return,
            Err(other) => left = other,
        }
    }
    drop(left);
}
