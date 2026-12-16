//! Errors as trait objects across the boundary. An error the island keeps, an `io::Error` given
//! back with a payload or what a function gives back a reference to, is held by the host by
//! the address of its slot, and the host formats it, asks for its source, its description and
//! its cause, and lets go of it through the support's exports. An error of the host's that the
//! island is handed is a `HostError`, which does the same through functions the host gives the
//! island: imported from the module `rydshift` in WebAssembly, and linked by their `rydshift_`
//! names natively.

use crate::__rydshift_extern_core::mem::ManuallyDrop;
use crate::__rydshift_extern_std::fmt::{self, Debug, Display, Formatter};
use crate::__rydshift_extern_std::io;
use crate::__rydshift_extern_std::{borrow::ToOwned, error::Error};
use crate::__rydshift_extern_std::{boxed::Box, convert::TryFrom, string::String, vec, vec::Vec};

use super::format::Spec;
use super::handle::{self, Address, Placed};
use super::homes::{self, Home};
use super::kept;
use super::{Decode, Encode, Fault, Handing, Input, Malformed, TooLong};

/// An error trait object the island keeps for the host.
pub enum Kept {
    /// An `io::Error` with a payload, which the host holds as the payload, until a function is
    /// given it back by value, which moves it out of its slot and frees that.
    Io(io::Error),
    /// An error a function gave back a reference to: the host holds the reference no longer
    /// than it holds what it borrows from, as the program does.
    Shown(*const (dyn Error + 'static)),
    /// The bits of an `io::Error` a function gave back a reference to, whose payload stays the
    /// payload of the error they are of.
    Lent(ManuallyDrop<io::Error>),
}

/// Where the island keeps an error for the host, and the size and alignment of the error, which
/// `size_of_val` and `align_of_val` give of it there.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct KeptAt {
    pub address: Address,
    pub size: usize,
    pub align: usize,
}

impl KeptAt {
    fn of(address: Address, error: &dyn Error) -> KeptAt {
        KeptAt {
            address,
            size: std::mem::size_of_val(error),
            align: std::mem::align_of_val(error),
        }
    }
}

impl Encode for KeptAt {
    fn encode(&self, output: &mut Vec<u8>) -> Result<(), TooLong> {
        self.address.encode(output)?;
        self.size.encode(output)?;
        self.align.encode(output)
    }
}

/// Keeps `error`, an `io::Error` whose payload is of the size and alignment `layout` gives, for
/// the host.
pub fn keep(error: io::Error, (size, align): (usize, usize)) -> KeptAt {
    KeptAt {
        address: handle::give(Kept::Io(error)),
        size,
        align,
    }
}

/// Keeps `error`, an `io::Error` with a payload that stays where it is, for the host to read.
pub fn lend(error: &io::Error, (size, align): (usize, usize)) -> KeptAt {
    // SAFETY: the bits are never dropped, and are read only while the host holds the reference.
    let bits = ManuallyDrop::new(unsafe { std::ptr::read(error) });
    KeptAt {
        address: handle::give(Kept::Lent(bits)),
        size,
        align,
    }
}

/// The `io::Error` kept at `address` as its bits, inside what `handing` says the host hands over:
/// its payload stays where it is for as long as the host holds it.
///
/// # Safety
///
/// As for [`take`], and what is given is never dropped while the host holds the error.
pub unsafe fn copied(address: Address, handing: Handing) -> Result<io::Error, Malformed> {
    // SAFETY: the caller's promise.
    let error: &io::Error = match unsafe { handle::borrow::<Kept>(address) } {
        Kept::Io(error) => error,
        Kept::Lent(error) => error,
        Kept::Shown(_) => return Err(Malformed::Moved),
    };
    // SAFETY: the caller's promise.
    let bits = unsafe { std::ptr::read(error) };
    match handing {
        Handing::Taken | Handing::Lent | Handing::Answered => {}
        Handing::Borrowed | Handing::Shared => {
            // SAFETY: the caller's promise, and the error is dropped only as what is given is.
            homes::leave(unsafe { Home::of(Placed::<Kept>::at(address)) });
        }
    }
    Ok(bits)
}

/// Keeps a reference to `error` for the host.
pub fn show(error: &(dyn Error + 'static)) -> KeptAt {
    KeptAt::of(handle::give(Kept::Shown(error)), error)
}

/// Keeps a reference to `error`, which borrows from an error the host holds, for the host, which
/// lets go of it before it lets go of what it borrows from.
fn show_borrowed(error: &dyn Error) -> KeptAt {
    let borrowed: *const dyn Error = error;
    // SAFETY: only the lifetime of the object changes, and the host reads the error through the
    // pointer only while it holds the error it borrows from.
    let kept =
        unsafe { std::mem::transmute::<*const dyn Error, *const (dyn Error + 'static)>(borrowed) };
    KeptAt::of(handle::give(Kept::Shown(kept)), error)
}

/// The `io::Error` kept at `address`, moved out: the host gave it back to a function by value,
/// and holds the address no longer.
///
/// # Safety
///
/// `address` was given by [`keep`] or [`show`], and the host has not let go of it.
pub unsafe fn take(address: Address) -> Result<io::Error, Malformed> {
    // SAFETY: the caller's promise.
    if let Kept::Shown(_) | Kept::Lent(_) = unsafe { handle::borrow::<Kept>(address) } {
        return Err(Malformed::Moved);
    }
    // SAFETY: the caller's promise, and the host hands over an error it was given by value.
    match unsafe { handle::take::<Kept>(address) } {
        Kept::Io(error) => Ok(error),
        Kept::Shown(_) | Kept::Lent(_) => Err(Malformed::Moved),
    }
}

/// Runs `body` on the error kept at `address`.
///
/// # Safety
///
/// As for [`take`], and what a `Shown` error borrows from is still alive.
pub unsafe fn with<Answer>(
    address: Address,
    body: impl FnOnce(&(dyn Error + 'static)) -> Answer,
) -> Result<Answer, Malformed> {
    // SAFETY: the caller's promise.
    match unsafe { handle::borrow::<Kept>(address) } {
        Kept::Io(error) => with_payload(error, body),
        Kept::Lent(error) => with_payload(error, body),
        // SAFETY: the host holds the reference no longer than the program would, while what
        // it borrows from is alive.
        Kept::Shown(error) => Ok(body(unsafe { &**error })),
    }
}

fn with_payload<Answer>(
    error: &io::Error,
    body: impl FnOnce(&(dyn Error + 'static)) -> Answer,
) -> Result<Answer, Malformed> {
    error
        .get_ref()
        .map(|payload| body(payload))
        .ok_or(Malformed::Moved)
}

/// An error the program refers to in what it answers: one the island keeps, by the address it
/// gave the host, or the program's, by the handle the host lends it by.
pub enum Shown {
    Kept(Address),
    Host(u64),
}

impl Decode for Shown {
    fn decode(input: &mut Input<'_>) -> Result<Self, Malformed> {
        match u8::decode(input)? {
            0 => Ok(Shown::Kept(Address::decode(input)?)),
            1 => Ok(Shown::Host(u64::decode(input)?)),
            tag => Err(Malformed::Tag(tag)),
        }
    }
}

/// The error `shown` refers to: the island's own where it keeps it, and the program's kept for
/// the export's call, which lends it for that long.
///
/// # Safety
///
/// As for [`with`], within an export's call.
pub unsafe fn shown<'shown>(shown: Shown) -> Result<&'shown (dyn Error + 'static), Malformed> {
    match shown {
        // SAFETY: the caller's promise.
        Shown::Kept(address) => match unsafe { handle::borrow::<Kept>(address) } {
            Kept::Io(error) => payload_of(error),
            Kept::Lent(error) => payload_of(error),
            // SAFETY: the host holds the reference no longer than the program would.
            Kept::Shown(error) => Ok(unsafe { &**error }),
        },
        // SAFETY: the export's call keeps what is kept until it returns.
        Shown::Host(handle) => Ok(unsafe { kept::keep(HostError::lent(handle)) }),
    }
}

fn payload_of(error: &io::Error) -> Result<&(dyn Error + 'static), Malformed> {
    error
        .get_ref()
        .map(|payload| -> &(dyn Error + 'static) { payload })
        .ok_or(Malformed::Moved)
}

/// What the support's export `error_format` writes: the error at `address` formatted with
/// `Debug` or `Display`, by the options of the host's formatter, or the formatter's error.
///
/// # Safety
///
/// As for [`with`].
pub unsafe fn format(
    address: Address,
    debug: bool,
    spec: Spec,
    output: &mut Vec<u8>,
) -> Result<(), Fault> {
    let mut written = String::new();
    // SAFETY: the caller's promise.
    let result = unsafe {
        with(address, |error| {
            let mut formatter = spec.formatter(&mut written);
            if debug {
                Debug::fmt(error, &mut formatter)
            } else {
                Display::fmt(error, &mut formatter)
            }
        })
    }?;
    Ok(result.map(|()| written.as_str()).encode(output)?)
}

/// What the support's export `error_format` answers: the host wrote the address of an error the
/// island keeps, whether to format it with `Debug`, and its formatter's options.
pub fn answer_format(input: &[u8], output: &mut Vec<u8>) -> Result<(), Fault> {
    let mut input = Input::new(input);
    let address = Address::decode(&mut input)?;
    let debug = bool::decode(&mut input)?;
    let spec = Spec::decode(&mut input)?;
    input.finish()?;
    // SAFETY: the host hands an address the island gave it for an error, which it holds.
    unsafe { format(address, debug, spec, output) }
}

/// What the support's export `error_source` answers: the host wrote the address of an error the
/// island keeps, and is given that of its source, kept for it, or none.
pub fn answer_source(input: &[u8], output: &mut Vec<u8>) -> Result<(), Fault> {
    let mut input = Input::new(input);
    let address = Address::decode(&mut input)?;
    input.finish()?;
    // SAFETY: as for `answer_format`.
    Ok(unsafe { source(address) }?.encode(output)?)
}

/// The source of the error at `address`, kept for the host, or none.
///
/// # Safety
///
/// As for [`with`].
pub unsafe fn source(address: Address) -> Result<Option<KeptAt>, Malformed> {
    // SAFETY: the caller's promise; the source borrows from the error, which the host holds
    // for as long as it holds the source.
    unsafe { with(address, |error| error.source().map(show)) }
}

/// What the support's export `error_description` answers: the host wrote the address of an error
/// the island keeps, and is given the text of its deprecated `description`.
pub fn answer_description(input: &[u8], output: &mut Vec<u8>) -> Result<(), Fault> {
    let mut input = Input::new(input);
    let address = Address::decode(&mut input)?;
    input.finish()?;
    // SAFETY: as for `answer_format`.
    let text = unsafe { with(address, |error| description_of(error).to_owned()) }?;
    Ok(text.as_str().encode(output)?)
}

/// What the support's export `error_cause` answers: the host wrote the address of an error the
/// island keeps, and is given that of its deprecated `cause`, kept for it, or none.
pub fn answer_cause(input: &[u8], output: &mut Vec<u8>) -> Result<(), Fault> {
    let mut input = Input::new(input);
    let address = Address::decode(&mut input)?;
    input.finish()?;
    // SAFETY: as for `answer_format`; the cause borrows from the error, which the host holds for
    // as long as it holds the cause.
    let cause = unsafe { with(address, |error| cause_of(error).map(show_borrowed)) }?;
    Ok(cause.encode(output)?)
}

/// `error`'s `description`, which the host asks for as the program's code does.
#[expect(
    deprecated,
    reason = "the program's code may call `description`, which crosses as it is"
)]
fn description_of(error: &dyn Error) -> &str {
    error.description()
}

/// `error`'s `cause`, which the host asks for as the program's code does.
#[expect(
    deprecated,
    reason = "the program's code may call `cause`, which crosses as it is"
)]
fn cause_of(error: &dyn Error) -> Option<&dyn Error> {
    error.cause()
}

/// Lets go of the error kept at `address`, dropping a payload still there.
///
/// # Safety
///
/// As for [`take`]; the host never hands `address` over again.
pub unsafe fn release(address: Address) {
    // SAFETY: the caller's promise.
    unsafe { handle::release::<Kept>(address) }
}
