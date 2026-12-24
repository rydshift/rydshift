//! Errors cross to an island and back. An `io::Error` in each of its forms: an operating
//! system's code, a kind, a message of the library's, text, and a payload of either side's,
//! which drops once as its owner drops it, given, lent, changed through a mutable borrow and
//! given back, in a struct, an option and a map among it. A payload of a type of the crate's is
//! that type on both sides, which the island tells apart by its type. A reference to one keeps
//! its payload where it is, the island's and the program's, one given back into what was lent
//! for as long as it lives. Text that is not UTF-8 crosses as its
//! bytes, and a reference to an error the island keeps stays there, formatted and asked for its
//! source. An error of the crate's that holds an `io::Error` is given back as itself and crosses
//! as the payload of one too. One a cell holds, lent while the program borrows it and kept by the
//! island as the borrow ends, the program's, a generic one and the island's, drops once.

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::error::Error;
use std::fmt;
use std::io::{self, ErrorKind, Write};
use std::mem::{align_of_val, size_of_val};
use std::ptr::NonNull;
use std::rc::Rc;
use std::string::FromUtf8Error;

/// Reads through a raw pointer, which sets the function around it aside.
macro_rules! set_aside {
    () => {
        let value = 0_u8;
        let pointer = &value as *const u8;
        let _ = unsafe { pointer.read() };
    };
}

#[derive(Debug)]
struct Cause;

impl fmt::Display for Cause {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("the cause")
    }
}

impl Error for Cause {}

/// An error that says where it was made, pads itself as a formatter asks, and says as it drops.
#[derive(Debug)]
struct Loud {
    name: String,
    cause: Cause,
}

impl Loud {
    fn new(name: &str) -> Loud {
        Loud {
            name: name.to_owned(),
            cause: Cause,
        }
    }
}

impl fmt::Display for Loud {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.pad(&format!("loud {}", self.name))
    }
}

impl Error for Loud {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        Some(&self.cause)
    }
}

impl Drop for Loud {
    fn drop(&mut self) {
        println!("dropping {}", self.name);
    }
}

/// A payload of a generic type, which the island holds by the program's handle, as it does no
/// value of a generic type.
#[derive(Debug)]
struct Marked<T>(T);

impl<T: fmt::Debug> fmt::Display for Marked<T> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "marked {:?}", self.0)
    }
}

impl<T: fmt::Debug> Error for Marked<T> {}

impl<T> Drop for Marked<T> {
    fn drop(&mut self) {
        println!("dropping marked");
    }
}

/// Keeps the cell an error is in for as long as the program holds what it gives back.
pub fn kept_failure(failure: &Rc<RefCell<io::Error>>) -> Rc<RefCell<io::Error>> {
    set_aside!();
    println!("keeping {}", failure.borrow());
    Rc::clone(failure)
}

/// Lends the island a cell of `error` while the program borrows it, and ends the borrow while the
/// island still holds the cell, which keeps the error: its payload drops once, as the last
/// holder of the cell lets go of it.
fn celled(error: io::Error) {
    let failure = Rc::new(RefCell::new(error));
    let reading = failure.borrow();
    let kept = kept_failure(&failure);
    drop(reading);
    println!("{} {}", kept.borrow(), Rc::strong_count(&failure));
    drop(kept);
    println!("the island's let go");
    drop(failure);
    println!("the program's let go");
}

static CAUSE: Cause = Cause;

/// An error of the crate's that holds an `io::Error`, and that an `io::Error` holds in turn as
/// its payload: given back as itself before it is walked as a payload.
#[derive(Debug)]
enum Wrapped {
    Io(io::Error),
    Plain(String),
}

impl fmt::Display for Wrapped {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Wrapped::Io(error) => write!(formatter, "wrapped io: {error}"),
            Wrapped::Plain(text) => write!(formatter, "wrapped {text}"),
        }
    }
}

impl Error for Wrapped {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Wrapped::Io(error) => Some(error),
            Wrapped::Plain(_) => None,
        }
    }
}

fn wrapped(inner: bool) -> Result<u8, Wrapped> {
    set_aside!();
    if inner {
        Err(Wrapped::Io(io::Error::other("inner")))
    } else {
        Err(Wrapped::Plain("plain".to_owned()))
    }
}

fn rewrapped(error: Wrapped) -> io::Error {
    set_aside!();
    io::Error::new(ErrorKind::InvalidInput, error)
}

fn os_error(code: i32) -> io::Error {
    set_aside!();
    io::Error::from_raw_os_error(code)
}

fn kind_error() -> io::Error {
    set_aside!();
    ErrorKind::TimedOut.into()
}

fn library_error() -> io::Error {
    set_aside!();
    let mut none: &mut [u8] = &mut [];
    match none.write_all(b"more") {
        Ok(()) => io::Error::other("wrote into nothing"),
        Err(error) => error,
    }
}

fn text_error(text: &str) -> io::Error {
    set_aside!();
    io::Error::other(text.to_owned())
}

fn loud_error(name: &str) -> io::Error {
    set_aside!();
    io::Error::new(ErrorKind::InvalidData, Loud::new(name))
}

fn described(error: &io::Error) -> String {
    set_aside!();
    let source = error.source().map(ToString::to_string);
    format!(
        "{error} | {error:?} | [{error:>12}] | {:?} | {:?} | {source:?}",
        error.kind(),
        error.raw_os_error()
    )
}

fn taken(error: io::Error) -> String {
    set_aside!();
    let held = error
        .get_ref()
        .map(|payload| (payload.is::<Loud>(), payload.to_string()));
    println!("the island holds {held:?}");
    drop(error);
    println!("the island dropped it");
    format!("{held:?}")
}

fn reworded(error: &mut io::Error) {
    set_aside!();
    *error = io::Error::new(error.kind(), format!("reworded {error}"));
}

fn passed(error: io::Error) -> io::Error {
    set_aside!();
    error
}

fn decoded(bytes: Vec<u8>) -> Result<String, FromUtf8Error> {
    set_aside!();
    String::from_utf8(bytes)
}

fn undone(error: FromUtf8Error) -> (usize, Option<usize>, Vec<u8>) {
    set_aside!();
    let utf8 = error.utf8_error();
    (utf8.valid_up_to(), utf8.error_len(), error.into_bytes())
}

fn cause(deep: bool) -> Option<&'static (dyn Error + 'static)> {
    set_aside!();
    deep.then_some(&CAUSE as &(dyn Error + 'static))
}

/// An error and where it was met, which crosses as its fields.
#[derive(Debug)]
struct Failure {
    at: u32,
    error: io::Error,
}

#[expect(
    clippy::io_other_error,
    reason = "the fixture holds an error made by `io::Error::new` with `ErrorKind::Other`"
)]
fn failed(at: u32) -> Failure {
    set_aside!();
    Failure {
        at,
        error: io::Error::new(ErrorKind::Other, Loud::new("failure")),
    }
}

/// The first of errors lent, given back where it is: its payload, either side's, stays there for
/// as long as the reference does.
fn first_of(errors: &[io::Error]) -> Option<&io::Error> {
    set_aside!();
    errors.first()
}

/// The source of an error lent, shown where it is for as long as the program reads it.
fn source_of(error: &io::Error) -> Option<&(dyn Error + 'static)> {
    set_aside!();
    error.source()
}

fn maybe(failing: bool) -> Option<io::Error> {
    set_aside!();
    failing.then(|| io::Error::new(ErrorKind::Interrupted, Loud::new("maybe")))
}

#[expect(
    clippy::io_other_error,
    reason = "the fixture holds an error made by `io::Error::new` with `ErrorKind::Other`"
)]
fn mapped() -> BTreeMap<u8, io::Error> {
    set_aside!();
    BTreeMap::from([
        (1, io::Error::from_raw_os_error(13)),
        (2, io::Error::new(ErrorKind::Other, Loud::new("mapped"))),
    ])
}

/// Errors the island keeps, as a `NonNull` keeps the type there.
struct Journal {
    errors: Vec<io::Error>,
    start: NonNull<u8>,
}

impl Journal {
    fn new() -> Journal {
        Journal {
            errors: Vec::new(),
            start: NonNull::dangling(),
        }
    }

    fn record(&mut self, error: io::Error) {
        self.errors.push(error);
    }

    fn last(&self) -> Option<&io::Error> {
        let _ = self.start == NonNull::dangling();
        self.errors.last()
    }
}

fn shown(error: &io::Error) {
    println!("{error}");
    println!("{error:?}");
    println!("[{error:<14}] [{error:^14}]");
    println!("{:?} {:?}", error.kind(), error.raw_os_error());
    let source = error.source().map(|source| format!("{source} {source:?}"));
    println!("{source:?}");
    if let Some(payload) = error.get_ref() {
        println!("{} {}", size_of_val(payload), align_of_val(payload));
    }
}

#[expect(
    clippy::io_other_error,
    reason = "the fixture holds `io::Error::new` of `ErrorKind::Other`, whose payload crosses as written"
)]
pub fn main() {
    shown(&os_error(2));
    shown(&kind_error());
    shown(&library_error());
    shown(&text_error("text of the island's"));
    let island = loud_error("island");
    shown(&island);
    println!("{}", described(&island));
    println!("{}", described(&io::Error::from_raw_os_error(2)));
    println!("{}", described(&ErrorKind::NotFound.into()));
    println!("{}", described(&io::Error::other("text of the program's")));
    let program = io::Error::new(ErrorKind::Unsupported, Loud::new("program"));
    println!("{}", described(&program));
    println!("{}", taken(program));
    println!("{}", taken(island));
    let mut changed = io::Error::new(ErrorKind::BrokenPipe, Loud::new("changed"));
    reworded(&mut changed);
    shown(&changed);
    #[expect(
        clippy::io_other_error,
        reason = "the fixture holds an error made by `io::Error::new` with `ErrorKind::Other`"
    )]
    let back = passed(io::Error::new(ErrorKind::Other, Loud::new("round trip")));
    shown(&back);
    drop(back);
    println!("after the round trip");
    let lent = [
        io::Error::other("lent here"),
        loud_error("lent"),
        os_error(2),
    ];
    let first = first_of(&lent);
    let again = first_of(lent.get(1..).unwrap_or_default());
    println!(
        "{:?} {:?}",
        first.map(ToString::to_string),
        again.map(ToString::to_string)
    );
    let outer = rewrapped(Wrapped::Io(io::Error::other("inner")));
    println!("{:?}", source_of(&outer).map(ToString::to_string));
    let kept = passed(loud_error("kept"));
    shown(&kept);
    drop(kept);
    println!("after the kept one");
    match decoded(vec![b'o', b'k', 0xF0, 0x9F]) {
        Ok(text) => println!("{text}"),
        Err(error) => {
            println!("{error} | {error:?}");
            println!("{:?}", undone(error));
        }
    }
    println!("{:?}", decoded("fine".as_bytes().to_vec()));
    match cause(true) {
        Some(found) => println!("{found} {found:?} {:?}", found.source().is_none()),
        None => println!("no cause"),
    }
    println!("{:?}", cause(false).is_none());
    let failure = failed(7);
    println!(
        "{} {} {:?}",
        failure.at,
        failure.error,
        failure.error.kind()
    );
    drop(failure);
    println!("after the failure");
    println!("{:?}", maybe(false).is_none());
    if let Some(error) = maybe(true) {
        shown(&error);
    }
    println!("after maybe");
    for (key, error) in mapped() {
        println!("{key}: {error} {:?}", error.kind());
    }
    println!("after the map");
    println!("{:?} {:?}", wrapped(true), wrapped(false));
    let rewrapped = rewrapped(Wrapped::Io(io::Error::other("the program's")));
    shown(&rewrapped);
    println!(
        "{:?}",
        rewrapped
            .get_ref()
            .and_then(|payload| payload.downcast_ref::<Wrapped>())
            .map(ToString::to_string)
    );
    let mut journal = Journal::new();
    println!("{:?}", journal.last().is_none());
    journal.record(io::Error::new(ErrorKind::NotFound, Loud::new("journaled")));
    if let Some(last) = journal.last() {
        shown(last);
    }
    journal.record(io::Error::new(
        ErrorKind::Unsupported,
        Loud::new("the program's"),
    ));
    if let Some(last) = journal.last() {
        shown(last);
    }
    drop(journal);
    println!("after the journal");
    celled(io::Error::new(ErrorKind::Other, Loud::new("celled")));
    celled(io::Error::new(ErrorKind::Other, Marked(7_u8)));
    celled(loud_error("celled island"));
}
