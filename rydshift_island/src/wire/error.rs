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
use crate::__rydshift_extern_std::sync::OnceLock;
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

#[cfg(target_family = "wasm")]
#[link(wasm_import_module = "rydshift")]
unsafe extern "C" {
    #[link_name = "error_description"]
    fn host_description(handle: u64) -> i64;
    #[link_name = "error_cause"]
    fn host_cause(handle: u64) -> u64;
    #[link_name = "error_format"]
    fn host_format(handle: u64, debug: u32, spec: *const u8, length: usize) -> i64;
    #[link_name = "error_text"]
    fn host_text(into: *mut u8);
    #[link_name = "error_source"]
    fn host_source(handle: u64) -> u64;
    #[link_name = "error_release"]
    fn host_release(handle: u64, owned: u32);
}

#[cfg(not(target_family = "wasm"))]
unsafe extern "C" {
    #[link_name = "rydshift_error_description"]
    fn host_description(handle: u64) -> i64;
    #[link_name = "rydshift_error_cause"]
    fn host_cause(handle: u64) -> u64;
    #[link_name = "rydshift_error_format"]
    fn host_format(handle: u64, debug: u32, spec: *const u8, length: usize) -> i64;
    #[link_name = "rydshift_error_text"]
    fn host_text(into: *mut u8);
    #[link_name = "rydshift_error_source"]
    fn host_source(handle: u64) -> u64;
    #[link_name = "rydshift_error_release"]
    fn host_release(handle: u64, owned: u32);
}

/// An error of the host's, held by the handle the host gave it: the payload of an `io::Error`
/// the island was handed, or the source of another. The island lets go of it as it drops it,
/// saying whether it owned it, which the host then drops.
pub struct HostError {
    handle: u64,
    owned: bool,
    source: OnceLock<Option<Box<HostError>>>,
    description: OnceLock<String>,
    cause: OnceLock<Option<Box<HostError>>>,
}

impl HostError {
    /// The host's error at `handle`, which the island was given.
    pub fn new(handle: u64) -> Self {
        HostError {
            handle,
            owned: true,
            source: OnceLock::new(),
            description: OnceLock::new(),
            cause: OnceLock::new(),
        }
    }

    /// The host's error at `handle`, which the island is lent: a source, or the payload of an
    /// error lent for a call.
    pub fn lent(handle: u64) -> Self {
        HostError {
            handle,
            owned: false,
            source: OnceLock::new(),
            description: OnceLock::new(),
            cause: OnceLock::new(),
        }
    }

    /// The handle, which the host is given back with the error it owns: the island lets go of
    /// the source it found, which is its own, and not of the error. One it is lent stays.
    pub fn into_handle(self) -> Result<u64, HostError> {
        if !self.owned {
            return Err(self);
        }
        let mut held = std::mem::ManuallyDrop::new(self);
        drop(held.source.take());
        drop(held.cause.take());
        drop(held.description.take());
        Ok(held.handle)
    }

    /// The handle, which the host reads the error by without taking it back.
    pub fn handle(&self) -> u64 {
        self.handle
    }

    /// Writes the error as the host formats it, with `Debug` or `Display`, by `formatter`'s
    /// options, where `formatter` writes.
    fn written(&self, debug: bool, formatter: &mut Formatter<'_>) -> fmt::Result {
        let mut spec = Vec::new();
        if Spec::of(formatter).encode(&mut spec).is_err() {
            return Err(fmt::Error);
        }
        // SAFETY: the host formats the error it gave this handle for and keeps the text until
        // it is asked for it, which follows at once into room for as many bytes as it says.
        let length =
            unsafe { host_format(self.handle, u32::from(debug), spec.as_ptr(), spec.len()) };
        let Ok(length) = usize::try_from(length) else {
            return Err(fmt::Error);
        };
        let mut text = vec![0_u8; length];
        // SAFETY: `text` has room for the `length` bytes the host writes.
        unsafe { host_text(text.as_mut_ptr()) };
        // The host's text is its own `String`, which is UTF-8.
        let text = String::from_utf8(text).map_err(|_| fmt::Error)?;
        formatter.write_str(&text)
    }

    /// The text of the error's `description` as the host gives it. A host that failed to give
    /// one has a panic of the program's to raise as the island's call returns, and the text it
    /// left meanwhile is empty.
    fn described(&self) -> String {
        // SAFETY: the host keeps the text of the description of the error it gave this handle
        // for until it is asked for it, which follows at once into room for as many bytes.
        let length = unsafe { host_description(self.handle) };
        let Ok(length) = usize::try_from(length) else {
            return String::new();
        };
        let mut text = vec![0_u8; length];
        // SAFETY: `text` has room for the `length` bytes the host writes.
        unsafe { host_text(text.as_mut_ptr()) };
        // The host's text is its own `String`, which is UTF-8, and so is read whole.
        String::from_utf8_lossy(&text).into_owned()
    }
}

impl Drop for HostError {
    fn drop(&mut self) {
        // SAFETY: the handle is the host's, and the island holds it no longer.
        unsafe { host_release(self.handle, u32::from(self.owned)) };
    }
}

impl Debug for HostError {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        self.written(true, formatter)
    }
}

impl Display for HostError {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        self.written(false, formatter)
    }
}

impl Error for HostError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        self.source
            .get_or_init(|| {
                // SAFETY: the host answers the handle of the source of the error it gave this
                // handle for, or 0 where it has none.
                let source = unsafe { host_source(self.handle) };
                (source != 0).then(|| Box::new(HostError::lent(source)))
            })
            .as_deref()
            .map(|source| source as &(dyn Error + 'static))
    }

    fn description(&self) -> &str {
        self.description.get_or_init(|| self.described())
    }

    fn cause(&self) -> Option<&dyn Error> {
        self.cause
            .get_or_init(|| {
                // SAFETY: the host answers the handle of the cause of the error it gave this
                // handle for, which it lends, or 0 where it has none.
                let cause = unsafe { host_cause(self.handle) };
                (cause != 0).then(|| Box::new(HostError::lent(cause)))
            })
            .as_deref()
            .map(|cause| cause as &dyn Error)
    }
}
