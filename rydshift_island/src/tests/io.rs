//! An `io::Error` and the error of text that is not UTF-8, both ways, with a host that answers
//! the island's questions of its errors from a table.

use std::collections::BTreeMap;
use std::error::Error;
use std::fmt;
use std::io::{self, ErrorKind};
use std::{borrow::ToOwned, cell::RefCell, string::ToString};
use std::{format, string::String, thread_local, vec, vec::Vec};

use super::wire::{decoded, encoded};
use crate::wire::error::{self, Kept};
use crate::wire::format::Spec;
use crate::wire::handle::{self, Address};
use crate::wire::lend::Held;
use crate::wire::{Decode, Forget, Give, Input, Malformed};

/// An error of the host's: its text with `Display` and with `Debug`, its source's handle, and
/// its deprecated description and cause's handle, which are the trait's defaults unless a test
/// describes it.
struct Hosted {
    display: &'static str,
    debug: &'static str,
    source: u64,
    description: &'static str,
    cause: u64,
}

thread_local! {
    static HOSTED: RefCell<BTreeMap<u64, Hosted>> = const { RefCell::new(BTreeMap::new()) };
    static RELEASED: RefCell<Vec<(u64, bool)>> = const { RefCell::new(Vec::new()) };
    static TEXT: RefCell<Vec<u8>> = const { RefCell::new(Vec::new()) };
    static SPECS: RefCell<Vec<Vec<u8>>> = const { RefCell::new(Vec::new()) };
}

#[unsafe(no_mangle)]
extern "C" fn rydshift_error_format(
    handle: u64,
    debug: u32,
    spec: *const u8,
    length: usize,
) -> i64 {
    // SAFETY: the island hands the bytes of a spec it holds for the call.
    let spec = unsafe { std::slice::from_raw_parts(spec, length) }.to_vec();
    SPECS.with(|specs| specs.borrow_mut().push(spec));
    let text = HOSTED.with(|hosted| {
        hosted.borrow().get(&handle).map(|error| {
            if debug == 1 {
                error.debug
            } else {
                error.display
            }
        })
    });
    match text {
        Some(text) => {
            TEXT.with(|kept| *kept.borrow_mut() = text.as_bytes().to_vec());
            i64::try_from(text.len()).unwrap_or(-1)
        }
        None => -1,
    }
}

#[unsafe(no_mangle)]
extern "C" fn rydshift_error_text(into: *mut u8) {
    TEXT.with(|kept| {
        let kept = kept.borrow();
        // SAFETY: the island made room for the bytes the last format said there are.
        unsafe { std::ptr::copy_nonoverlapping(kept.as_ptr(), into, kept.len()) };
    });
}

#[unsafe(no_mangle)]
extern "C" fn rydshift_error_source(handle: u64) -> u64 {
    HOSTED.with(|hosted| hosted.borrow().get(&handle).map_or(0, |error| error.source))
}

#[unsafe(no_mangle)]
extern "C" fn rydshift_error_description(handle: u64) -> i64 {
    let text = HOSTED.with(|hosted| hosted.borrow().get(&handle).map(|error| error.description));
    match text {
        Some(text) => {
            TEXT.with(|kept| *kept.borrow_mut() = text.as_bytes().to_vec());
            i64::try_from(text.len()).unwrap_or(-1)
        }
        None => -1,
    }
}

#[unsafe(no_mangle)]
extern "C" fn rydshift_error_cause(handle: u64) -> u64 {
    HOSTED.with(|hosted| hosted.borrow().get(&handle).map_or(0, |error| error.cause))
}

#[unsafe(no_mangle)]
extern "C" fn rydshift_error_release(handle: u64, owned: u32) {
    RELEASED.with(|released| released.borrow_mut().push((handle, owned == 1)));
}

pub(super) fn host(handle: u64, display: &'static str, debug: &'static str, source: u64) {
    HOSTED.with(|hosted| {
        hosted.borrow_mut().insert(
            handle,
            Hosted {
                display,
                debug,
                source,
                description: "description() is deprecated; use Display",
                cause: source,
            },
        );
    });
}

/// Gives the host's error at `handle` a description and a cause of its own.
pub(super) fn describe(handle: u64, description: &'static str, cause: u64) {
    HOSTED.with(|hosted| {
        if let Some(error) = hosted.borrow_mut().get_mut(&handle) {
            error.description = description;
            error.cause = cause;
        }
    });
}

pub(super) fn released() -> Vec<(u64, bool)> {
    RELEASED.with(|released| released.borrow_mut().drain(..).collect())
}

pub(super) fn given(error: io::Error) -> Vec<u8> {
    let mut output = Vec::new();
    assert_eq!(error.give(&mut output), Ok(()));
    output
}

/// Text as the codec writes it: in no allocation the island copies, its length, then its bytes.
pub(super) fn text(value: &str) -> Vec<u8> {
    let mut bytes = vec![0];
    bytes.extend(u32::try_from(value.len()).unwrap_or(u32::MAX).to_le_bytes());
    bytes.extend_from_slice(value.as_bytes());
    bytes
}

pub(super) fn tagged(tag: u8, parts: &[&[u8]]) -> Vec<u8> {
    let mut bytes = vec![tag];
    for part in parts {
        bytes.extend_from_slice(part);
    }
    bytes
}

#[test]
fn an_error_without_a_payload_is_what_it_holds_both_ways() {
    let os = tagged(0, &[&2_i32.to_le_bytes()]);
    let read = decoded::<io::Error>(&os);
    assert_eq!(read.as_ref().map(io::Error::raw_os_error), Ok(Some(2)));
    assert_eq!(read.map(given), Ok(os));

    let kind = tagged(1, &[&text("TimedOut")]);
    let read = decoded::<io::Error>(&kind);
    assert_eq!(
        read.as_ref().map(|error| format!("{error:?}")),
        Ok(format!("{:?}", io::Error::from(ErrorKind::TimedOut)))
    );
    assert_eq!(read.map(given), Ok(kind));

    let message = tagged(
        2,
        &[&text("WriteZero"), &text("failed to write whole buffer")],
    );
    let read = decoded::<io::Error>(&message);
    assert_eq!(
        read.as_ref().map(|error| format!("{error:?}")),
        Ok(format!(
            "{:?}",
            io::const_error!(ErrorKind::WriteZero, "failed to write whole buffer")
        ))
    );
    assert_eq!(read.map(given), Ok(message));
}

#[test]
fn a_kind_or_a_message_the_library_has_not_is_refused() {
    assert_eq!(
        decoded::<io::Error>(&tagged(1, &[&text("Sideways")])).map(|_| ()),
        Err(Malformed::Kind)
    );
    assert_eq!(
        decoded::<io::Error>(&tagged(2, &[&text("WriteZero"), &text("made up")])).map(|_| ()),
        Err(Malformed::Message)
    );
    assert_eq!(
        decoded::<io::Error>(&[6]).map(|_| ()),
        Err(Malformed::Tag(6))
    );
}

#[test]
fn every_kind_crosses_by_its_name() {
    let names = [
        "NotFound",
        "PermissionDenied",
        "ConnectionRefused",
        "ConnectionReset",
        "HostUnreachable",
        "NetworkUnreachable",
        "ConnectionAborted",
        "NotConnected",
        "AddrInUse",
        "AddrNotAvailable",
        "NetworkDown",
        "BrokenPipe",
        "AlreadyExists",
        "WouldBlock",
        "NotADirectory",
        "IsADirectory",
        "DirectoryNotEmpty",
        "ReadOnlyFilesystem",
        "FilesystemLoop",
        "StaleNetworkFileHandle",
        "InvalidInput",
        "InvalidData",
        "TimedOut",
        "WriteZero",
        "StorageFull",
        "NotSeekable",
        "QuotaExceeded",
        "FileTooLarge",
        "ResourceBusy",
        "ExecutableFileBusy",
        "Deadlock",
        "CrossesDevices",
        "TooManyLinks",
        "InvalidFilename",
        "ArgumentListTooLong",
        "Interrupted",
        "Unsupported",
        "UnexpectedEof",
        "OutOfMemory",
        "InProgress",
        "TooManyOpenFiles",
        "InputOutputError",
        "Other",
        "Uncategorized",
    ];
    for name in names {
        let kind = decoded::<ErrorKind>(&text(name));
        assert_eq!(
            kind.as_ref().map(|kind| format!("{kind:?}")),
            Ok(name.to_owned())
        );
        assert_eq!(kind.as_ref().map(encoded), Ok(Ok(text(name))));
    }
}

#[test]
fn every_message_the_runtimes_make_is_one_the_library_makes() {
    let runtimes = [
        include_str!("../../../mirror/typescript/src/env/host.ts"),
        include_str!("../../../mirror/typescript/src/fs/functions.ts"),
        include_str!("../../../mirror/typescript/src/fs/metadata.ts"),
        include_str!("../../../mirror/typescript/src/io/buffered/writer.ts"),
        include_str!("../../../mirror/typescript/src/io/error.ts"),
        include_str!("../../../mirror/typescript/src/io/read/defaults.ts"),
        include_str!("../../../mirror/typescript/src/io/read/readers.ts"),
        include_str!("../../../mirror/typescript/src/io/write.ts"),
    ];
    let mut checked = 0_usize;
    for source in runtimes {
        let flat = source.split_whitespace().collect::<Vec<_>>().join(" ");
        for made in flat.split("tag: \"SimpleMessage\", ").skip(1) {
            let mut quoted = made.split('"');
            let (Some(_), Some(kind), Some(_), Some(message)) =
                (quoted.next(), quoted.next(), quoted.next(), quoted.next())
            else {
                panic!("a message made without its kind and text: {made}");
            };
            let mut bytes = tagged(2, &[&text(kind), &text(message)]);
            let read = decoded::<io::Error>(&bytes);
            assert!(
                read.is_ok(),
                "`{kind}` `{message}` is no message of the library's"
            );
            bytes.clear();
            checked += 1;
        }
    }
    assert!(checked >= 11, "only {checked} messages were found");
}

#[test]
fn a_payload_made_from_text_is_made_again_from_it() {
    let read = decoded::<io::Error>(&tagged(3, &[&text("Other"), &text("no luck")]));
    assert_eq!(
        read.as_ref().map(|error| format!("{error:?} {error}")),
        Ok(format!("{0:?} {0}", io::Error::other("no luck")))
    );
}

#[test]
fn an_error_of_the_hosts_formats_and_finds_its_source_through_the_host() -> Result<(), Malformed> {
    host(41, "outer", "Outer", 42);
    host(42, "inner", "Inner", 0);
    let read = decoded::<io::Error>(&tagged(4, &[&text("InvalidData"), &41_u64.to_le_bytes()]));
    let Ok(read) = read else {
        panic!("{read:?}");
    };
    assert_eq!(format!("{read}"), "outer");
    assert_eq!(
        format!("{read:?}"),
        "Custom { kind: InvalidData, error: Outer }"
    );
    // The host is told how the island's formatter formats, and pads what it writes itself.
    assert_eq!(
        read.get_ref().map(|payload| format!("{payload:>#9}")),
        Some("outer".to_owned())
    );
    let spec = SPECS
        .with(|specs| specs.borrow().last().cloned())
        .unwrap_or_default();
    assert_eq!(
        decoded::<Spec>(&spec).map(|spec| {
            let mut written = String::new();
            let formatter = spec.formatter(&mut written);
            (formatter.width(), formatter.alternate())
        }),
        Ok((Some(9), true))
    );
    let source = read
        .get_ref()
        .and_then(|payload| payload.source())
        .map(|source| format!("{source} {source:?}"));
    assert_eq!(source, Some("inner Inner".to_owned()));
    released();
    // Given back, it is the host's again, and the island lets go of nothing but its source.
    assert_eq!(
        given(read),
        tagged(4, &[&text("InvalidData"), &41_u64.to_le_bytes()])
    );
    assert_eq!(released(), vec![(42, false)]);
    let bytes = tagged(4, &[&text("Other"), &43_u64.to_le_bytes()]);
    drop(decoded::<io::Error>(&bytes));
    assert_eq!(released(), vec![(43, true)]);
    // Lent for a call, the island owns it not, and says so as it lets go.
    lent(&bytes)?.forget();
    assert_eq!(released(), vec![(43, false)]);
    Ok(())
}

/// The error `bytes` are, as a value lent for a call holds it.
pub(super) fn lent(bytes: &[u8]) -> Result<io::Error, Malformed> {
    Input::new(bytes).lending(io::Error::decode)
}

#[derive(Debug)]
pub(super) struct Payload(pub(super) &'static str);

impl fmt::Display for Payload {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.pad(self.0)
    }
}

impl Error for Payload {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        Some(&Payload("below"))
    }
}

/// Where `bytes`, a kept error given back, say it is, and its size and alignment, which end it.
pub(super) fn kept_at(bytes: &[u8]) -> (Address, usize, usize) {
    let mut input = Input::new(
        bytes
            .get(bytes.len().saturating_sub(24)..)
            .unwrap_or_default(),
    );
    let address = Address::decode(&mut input).unwrap_or(Address(0));
    let size = usize::decode(&mut input).unwrap_or(0);
    (address, size, usize::decode(&mut input).unwrap_or(0))
}

#[test]
fn an_error_with_a_payload_of_the_islands_stays_there_for_the_host() -> Result<(), Malformed> {
    let given = given(io::Error::new(ErrorKind::NotFound, Payload("gone")));
    assert_eq!(given.get(..1), Some(&[5_u8][..]));
    let (address, size, align) = kept_at(&given);
    assert_eq!((size, align), (size_of::<Payload>(), align_of::<Payload>()));
    // The host hands it back by its address alone.
    let bytes = tagged(5, &[&text("NotFound"), &address.0.to_le_bytes()]);
    let mut output = Vec::new();
    // Right-aligned in six.
    let padded = decoded::<Spec>(&[b' ', 0, 0, 0, 2, 0, 0, 0, 1, 6, 0, 0, 0]).unwrap();
    // SAFETY: the address was given for an error the test holds.
    let formatted = unsafe { error::format(address, false, padded, &mut output) };
    assert_eq!(formatted, Ok(()));
    assert_eq!(output, tagged(0, &[&text("  gone")]));
    // SAFETY: as above.
    let source = unsafe { error::source(address) }?;
    let Some(source) = source else {
        panic!("the payload has a source");
    };
    assert_eq!(
        (source.size, source.align),
        (size_of::<Payload>(), align_of::<Payload>())
    );
    let source = source.address;
    assert_eq!(
        // SAFETY: the source borrows from the payload, which is still kept.
        unsafe { error::with(source, |error| error.to_string()) },
        Ok("below".to_owned())
    );
    // SAFETY: the host lets go of the source it was given.
    unsafe { error::release(source) };
    // Lent for a call, it stays where it is, the payload it is.
    let lent = lent(&bytes)?;
    assert!(
        lent.get_ref()
            .is_some_and(|payload| payload.is::<Payload>())
    );
    assert_eq!(
        format!("{lent:?}"),
        "Custom { kind: NotFound, error: Payload(\"gone\") }"
    );
    lent.forget();
    // Given back to a function, it is moved out, the payload it was.
    let moved = decoded::<io::Error>(&bytes)?;
    assert!(
        moved
            .get_ref()
            .is_some_and(|payload| payload.is::<Payload>())
    );
    Ok(())
}

#[test]
fn an_error_kept_for_the_host_lent_in_a_slice_again_and_again_stays_kept() -> Result<(), Malformed>
{
    let given = given(io::Error::new(ErrorKind::NotFound, Payload("again")));
    let (address, _, _) = kept_at(&given);
    let kept = tagged(5, &[&text("NotFound"), &address.0.to_le_bytes()]);
    let host = tagged(4, &[&text("Other"), &9_u64.to_le_bytes()]);
    let os = tagged(0, &[&2_i32.to_le_bytes()]);
    let calls = [
        ([&3_u32.to_le_bytes()[..], &host, &kept, &os].concat(), 1),
        ([&2_u32.to_le_bytes()[..], &kept, &os].concat(), 0),
    ];
    for (bytes, at) in calls {
        let held = Held::new();
        let errors: &[io::Error] = super::lend::lent(&bytes, &held)?;
        let mut answer = Vec::new();
        assert_eq!(errors.get(at).give(&mut answer), Ok(()));
        drop(held);
        let (shown, _, _) = kept_at(&answer);
        assert_eq!(
            // SAFETY: the host holds what it was shown, and the error it borrows from is kept.
            unsafe { error::with(shown, |error| error.to_string()) },
            Ok("again".to_owned())
        );
        // SAFETY: the host lets go of what it was shown.
        unsafe { error::release(shown) };
    }
    assert_eq!(
        // SAFETY: the host still holds the error it was given.
        unsafe { error::with(address, |error| error.to_string()) },
        Ok("again".to_owned())
    );
    Ok(())
}

#[test]
fn an_error_lent_by_reference_is_kept_as_one() {
    let payload = Payload("shown");
    let address = error::show(&payload).address;
    assert_eq!(
        // SAFETY: `payload` outlives the address.
        unsafe { error::with(address, |error| format!("{error:?}")) },
        Ok("Payload(\"shown\")".to_owned())
    );
    assert_eq!(
        // SAFETY: as above.
        unsafe { error::take(address) }.map(|_| ()),
        Err(Malformed::Moved)
    );
    // SAFETY: the host lets go of what it was shown.
    unsafe { handle::release::<Kept>(address) };
}

#[test]
fn text_that_is_not_utf8_crosses_as_its_bytes() {
    let Err(error) = String::from_utf8(vec![b'a', 0xFF]) else {
        panic!("0xFF is not UTF-8");
    };
    let mut output = Vec::new();
    assert_eq!(error.clone().give(&mut output), Ok(()));
    assert_eq!(decoded::<std::string::FromUtf8Error>(&output), Ok(error));
    assert_eq!(
        decoded::<std::string::FromUtf8Error>(&encoded(&b"ok".to_vec()).unwrap_or_default())
            .map(|_| ()),
        Err(Malformed::Text)
    );
}
