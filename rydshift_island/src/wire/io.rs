//! An `io::Error`, and the kind of one, and the error of text that is not UTF-8. A kind is the
//! name of its variant, as text, which like every text here has no capacity. An `io::Error` is a
//! byte that says which it is, then what it holds: 0, the operating system's code as an `i32`;
//! 1, its kind; 2, its kind and the message the library made it with; 3, its kind and the text
//! a payload made from text writes, which only the host knows a payload to be; 4, its kind and
//! the handle of the host's error that is its payload; 5, its kind and the address where the
//! island keeps it, which the host holds as its payload, followed, as the island gives one back,
//! by the payload's size and alignment (`error`). The island gives one back by value, as it
//! keeps one with a payload. One the island gives back a reference to keeps its payload where it
//! is: 6, its kind and the address of a reference to the payload the island keeps for the host
//! until the host lets go of it, with the payload's size and alignment; 7, its kind and the handle
//! of the host's error that is its payload, which the host reads without taking it back. A
//! payload of a type of the crate's that both sides hold crosses as its value (`payload`): 8, its
//! kind, then from the host the handle it holds the payload by, the identity of its type and its
//! value as bytes, and from the island the identity and the value.

use crate::__rydshift_extern_std::io::{self, ErrorKind};
use crate::__rydshift_extern_std::string::FromUtf8Error;
use crate::__rydshift_extern_std::{borrow::ToOwned, cell::Cell, string::ToString};
use crate::__rydshift_extern_std::{format, string::String, thread_local, vec::Vec};

use super::error::{self, HostError};
use super::forget::Forget;
use super::handle::Address;
use super::messages::simple_message;
use super::payload;
use super::{Decode, Encode, Give, Input, Malformed, TooLong};

/// Every kind, by its name.
const KINDS: [(&str, ErrorKind); 44] = [
    ("NotFound", ErrorKind::NotFound),
    ("PermissionDenied", ErrorKind::PermissionDenied),
    ("ConnectionRefused", ErrorKind::ConnectionRefused),
    ("ConnectionReset", ErrorKind::ConnectionReset),
    ("HostUnreachable", ErrorKind::HostUnreachable),
    ("NetworkUnreachable", ErrorKind::NetworkUnreachable),
    ("ConnectionAborted", ErrorKind::ConnectionAborted),
    ("NotConnected", ErrorKind::NotConnected),
    ("AddrInUse", ErrorKind::AddrInUse),
    ("AddrNotAvailable", ErrorKind::AddrNotAvailable),
    ("NetworkDown", ErrorKind::NetworkDown),
    ("BrokenPipe", ErrorKind::BrokenPipe),
    ("AlreadyExists", ErrorKind::AlreadyExists),
    ("WouldBlock", ErrorKind::WouldBlock),
    ("NotADirectory", ErrorKind::NotADirectory),
    ("IsADirectory", ErrorKind::IsADirectory),
    ("DirectoryNotEmpty", ErrorKind::DirectoryNotEmpty),
    ("ReadOnlyFilesystem", ErrorKind::ReadOnlyFilesystem),
    ("FilesystemLoop", ErrorKind::FilesystemLoop),
    ("StaleNetworkFileHandle", ErrorKind::StaleNetworkFileHandle),
    ("InvalidInput", ErrorKind::InvalidInput),
    ("InvalidData", ErrorKind::InvalidData),
    ("TimedOut", ErrorKind::TimedOut),
    ("WriteZero", ErrorKind::WriteZero),
    ("StorageFull", ErrorKind::StorageFull),
    ("NotSeekable", ErrorKind::NotSeekable),
    ("QuotaExceeded", ErrorKind::QuotaExceeded),
    ("FileTooLarge", ErrorKind::FileTooLarge),
    ("ResourceBusy", ErrorKind::ResourceBusy),
    ("ExecutableFileBusy", ErrorKind::ExecutableFileBusy),
    ("Deadlock", ErrorKind::Deadlock),
    ("CrossesDevices", ErrorKind::CrossesDevices),
    ("TooManyLinks", ErrorKind::TooManyLinks),
    ("InvalidFilename", ErrorKind::InvalidFilename),
    ("ArgumentListTooLong", ErrorKind::ArgumentListTooLong),
    ("Interrupted", ErrorKind::Interrupted),
    ("Unsupported", ErrorKind::Unsupported),
    ("UnexpectedEof", ErrorKind::UnexpectedEof),
    ("OutOfMemory", ErrorKind::OutOfMemory),
    ("InProgress", ErrorKind::InProgress),
    ("TooManyOpenFiles", ErrorKind::TooManyOpenFiles),
    ("InputOutputError", ErrorKind::InputOutputError),
    ("Other", ErrorKind::Other),
    ("Uncategorized", ErrorKind::Uncategorized),
];

impl Encode for ErrorKind {
    fn encode(&self, output: &mut Vec<u8>) -> Result<(), TooLong> {
        format!("{self:?}").as_str().encode(output)
    }
}

/// Text as it is written, without an owned string's capacity.
pub(super) fn text(input: &mut Input<'_>) -> Result<String, Malformed> {
    let length = input.length()?;
    let bytes = input.take(length)?;
    std::str::from_utf8(bytes)
        .map(str::to_owned)
        .map_err(|_| Malformed::Text)
}

impl Decode for ErrorKind {
    fn decode(input: &mut Input<'_>) -> Result<Self, Malformed> {
        let name = text(input)?;
        KINDS
            .iter()
            .find(|(listed, _)| *listed == name)
            .map(|(_, kind)| *kind)
            .ok_or(Malformed::Kind)
    }
}

thread_local! {
    /// Whether what is read is lent to the function for the call alone: a payload the island
    /// keeps then stays where the host holds it.
    static LENDING: Cell<bool> = const { Cell::new(false) };
}

/// Reads what `read` reads as what is lent for the call alone.
pub fn lending<Value>(read: impl FnOnce() -> Result<Value, Malformed>) -> Result<Value, Malformed> {
    let outer = LENDING.replace(true);
    let read = read();
    LENDING.set(outer);
    read
}

/// The payload the island keeps at `address`, lent for a call as an error of its own that
/// formats and finds its source as that payload does.
struct Shown(Address);

impl std::fmt::Debug for Shown {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        // SAFETY: the host holds the payload for the call, which this lends.
        unsafe { error::with(self.0, |error| std::fmt::Debug::fmt(error, formatter)) }
            .unwrap_or(Err(std::fmt::Error))
    }
}

impl std::fmt::Display for Shown {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        // SAFETY: as for `Debug`.
        unsafe { error::with(self.0, |error| std::fmt::Display::fmt(error, formatter)) }
            .unwrap_or(Err(std::fmt::Error))
    }
}

impl std::error::Error for Shown {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        // SAFETY: as for `Debug`; the source borrows from the payload, which outlives the call.
        let source = unsafe { error::with(self.0, |error| error.source().map(std::ptr::from_ref)) };
        // SAFETY: the payload, and so its source, outlives the call this lends it for.
        source.ok().flatten().map(|source| unsafe { &*source })
    }
}

// SAFETY: a payload the island keeps is `Send` and `Sync`, and this reaches nothing else.
unsafe impl Send for Shown {}
// SAFETY: as above.
unsafe impl Sync for Shown {}

impl Decode for io::Error {
    fn decode(input: &mut Input<'_>) -> Result<Self, Malformed> {
        match u8::decode(input)? {
            0 => Ok(io::Error::from_raw_os_error(i32::decode(input)?)),
            1 => Ok(io::Error::from(ErrorKind::decode(input)?)),
            2 => {
                let kind = ErrorKind::decode(input)?;
                simple_message(kind, &text(input)?).ok_or(Malformed::Message)
            }
            3 => {
                let kind = ErrorKind::decode(input)?;
                Ok(io::Error::new(kind, text(input)?))
            }
            4 => {
                let kind = ErrorKind::decode(input)?;
                let handle = u64::decode(input)?;
                // Lent for a call, the host's error stays the host's.
                let error = if LENDING.get() {
                    HostError::lent(handle)
                } else {
                    HostError::new(handle)
                };
                Ok(io::Error::new(kind, error))
            }
            5 => {
                let kind = ErrorKind::decode(input)?;
                let address = Address::decode(input)?;
                if LENDING.get() {
                    Ok(io::Error::new(kind, Shown(address)))
                } else {
                    // SAFETY: the host hands back an address the island gave it for a payload,
                    // which it holds until it lets go of it.
                    unsafe { error::take(address) }
                }
            }
            8 => {
                let kind = ErrorKind::decode(input)?;
                Ok(io::Error::new(kind, payload::read(input, LENDING.get())?))
            }
            tag => Err(Malformed::Tag(tag)),
        }
    }
}

/// An error a function gave back keeps a payload of the island's own there for the host, and
/// gives one of the host's back to it.
impl Give for io::Error {
    fn give(self, output: &mut Vec<u8>) -> Result<(), TooLong> {
        give(self, output)
    }
}

/// Writes `error` where it holds no payload, and says whether it did: the operating system's
/// code, a kind alone, or a kind and a message of the library's.
fn plain(error: &io::Error, output: &mut Vec<u8>) -> Result<bool, TooLong> {
    if let Some(code) = error.raw_os_error() {
        0_u8.encode(output)?;
        code.encode(output)?;
        return Ok(true);
    }
    if error.get_ref().is_some() {
        return Ok(false);
    }
    // A kind alone and a message of the library's are told apart as `Debug` tells them.
    if format!("{error:?}").starts_with("Kind(") {
        1_u8.encode(output)?;
        error.kind().encode(output)?;
    } else {
        2_u8.encode(output)?;
        error.kind().encode(output)?;
        error.to_string().as_str().encode(output)?;
    }
    Ok(true)
}

/// An error a function gives back a reference to keeps its payload where it is: the host reads
/// one of its own by its handle, and holds a reference to one of the island's, which a payload
/// lent for the call is to what the host keeps.
impl Encode for io::Error {
    fn encode(&self, output: &mut Vec<u8>) -> Result<(), TooLong> {
        if plain(self, output)? {
            return Ok(());
        }
        let Some(payload) = self.get_ref() else {
            return Ok(());
        };
        if let Some(host) = payload.downcast_ref::<HostError>() {
            7_u8.encode(output)?;
            self.kind().encode(output)?;
            return host.handle().encode(output);
        }
        let payload: &(dyn std::error::Error + 'static) = payload;
        // A payload lent for the call is one the host keeps, which outlives it.
        let kept = payload.downcast_ref::<Shown>().and_then(|lent| {
            // SAFETY: the host holds the payload for the call, which this lends.
            unsafe { error::with(lent.0, std::ptr::from_ref) }.ok()
        });
        // SAFETY: what the host keeps outlives the reference, which borrows what lends it.
        let shown = kept.map_or(payload, |kept| unsafe { &*kept });
        6_u8.encode(output)?;
        self.kind().encode(output)?;
        error::show(shown).encode(output)
    }
}

fn give(error: io::Error, output: &mut Vec<u8>) -> Result<(), TooLong> {
    if plain(&error, output)? {
        return Ok(());
    }
    let kind = error.kind();
    let Some(layout) = error.get_ref().map(|payload| {
        (
            std::mem::size_of_val(payload),
            std::mem::align_of_val(payload),
        )
    }) else {
        return Ok(());
    };
    let kept = match error.downcast::<HostError>().map(HostError::into_handle) {
        Ok(Ok(handle)) => {
            4_u8.encode(output)?;
            kind.encode(output)?;
            return handle.encode(output);
        }
        // An error the host lends is kept as any other.
        Ok(Err(lent)) => io::Error::new(kind, lent),
        Err(error) => error,
    };
    let Some(held) = kept.into_inner() else {
        return Ok(());
    };
    // One of a type of the crate's the program holds as its value moves to it.
    let mut moved = Vec::new();
    8_u8.encode(&mut moved)?;
    kind.encode(&mut moved)?;
    let held = match payload::give(held, &mut moved) {
        Ok(written) => {
            written?;
            output.extend(moved);
            return Ok(());
        }
        Err(held) => held,
    };
    5_u8.encode(output)?;
    kind.encode(output)?;
    error::keep(io::Error::new(kind, held), layout).encode(output)
}

/// A copy of an error lent for a call lets go of its payload: the program's copy without its
/// destructors, a handle of the host's as the island lets go of one it was lent.
impl Forget for io::Error {
    fn forget(self) {
        if let Some(payload) = self.into_inner() {
            payload::forget(payload);
        }
    }
}

/// An error of text is its bytes, the vector it holds them in: a reference to one copies them,
/// and one given back gives them up.
impl Encode for FromUtf8Error {
    fn encode(&self, output: &mut Vec<u8>) -> Result<(), TooLong> {
        self.as_bytes().to_vec().encode(output)
    }
}

impl Give for FromUtf8Error {
    fn give(self, output: &mut Vec<u8>) -> Result<(), TooLong> {
        self.into_bytes().encode(output)
    }
}

/// Text that is not UTF-8 is its bytes, the vector it holds them in; the error is made again
/// from them.
impl Decode for FromUtf8Error {
    fn decode(input: &mut Input<'_>) -> Result<Self, Malformed> {
        String::from_utf8(Vec::<u8>::decode(input)?)
            .err()
            .ok_or(Malformed::Text)
    }
}
