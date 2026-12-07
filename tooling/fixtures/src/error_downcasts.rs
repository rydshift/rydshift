//! A `dyn Error` told apart by the type of the value it was made of: `is`, `downcast_ref`,
//! `downcast_mut` and a box's `downcast`, of an object made in place, in generic code, of text,
//! by an upcast from a trait of the program's, inside an `io::Error`, and of the source of an
//! `IntoStringError`.

use std::error::Error;
use std::ffi::CString;
use std::fmt;
use std::io;

#[derive(Debug, PartialEq)]
struct Missing {
    key: u16,
}

impl fmt::Display for Missing {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "missing {}", self.key)
    }
}

impl Error for Missing {}

#[derive(Debug)]
struct Wrapped<T>(T);

impl<T: fmt::Debug> fmt::Display for Wrapped<T> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "wrapped {:?}", self.0)
    }
}

impl<T: fmt::Debug> Error for Wrapped<T> {}

trait Failure: Error {
    fn code(&self) -> u8;
}

impl Failure for Missing {
    fn code(&self) -> u8 {
        4
    }
}

fn boxed<E: Error + 'static>(error: E) -> Box<dyn Error> {
    Box::new(error)
}

fn told(label: &str, error: &(dyn Error + 'static)) {
    println!(
        "{label}: missing {} {:?}, wrapped u8 {}, wrapped i8 {}, fmt {}",
        error.is::<Missing>(),
        error.downcast_ref::<Missing>().map(|missing| missing.key),
        error.is::<Wrapped<u8>>(),
        error.is::<Wrapped<i8>>(),
        error.is::<fmt::Error>()
    );
}

pub fn main() {
    let made: Box<dyn Error> = Box::new(Missing { key: 1 });
    told("made", &*made);
    told("generic", &*boxed(Wrapped(3u8)));
    told("generic missing", &*boxed(Missing { key: 2 }));
    let text: Box<dyn Error> = "no such key".into();
    told("text", &*text);
    let sendable: Box<dyn Error + Send + Sync> = Box::new(Missing { key: 5 });
    println!(
        "sendable {} {:?}",
        sendable.is::<Missing>(),
        sendable.downcast_ref::<Missing>()
    );
    let failure: &dyn Failure = &Missing { key: 6 };
    println!("code {}", failure.code());
    let upcast: &dyn Error = failure;
    told("upcast", upcast);
    let mut changed: Box<dyn Error> = Box::new(Missing { key: 7 });
    if let Some(missing) = changed.downcast_mut::<Missing>() {
        missing.key = 70;
    }
    println!(
        "changed {changed}, other {:?}",
        changed.downcast_mut::<Wrapped<u8>>().is_some()
    );
    match boxed(Wrapped(9u8)).downcast::<Missing>() {
        Ok(missing) => println!("downcast to the wrong type {missing}"),
        Err(back) => match back.downcast::<Wrapped<u8>>() {
            Ok(wrapped) => println!("downcast back {}", wrapped.0),
            Err(other) => println!("not downcast {other}"),
        },
    }
    let sent: Box<dyn Error + Send> = Box::new(Missing { key: 8 });
    match sent.downcast::<Missing>() {
        Ok(missing) => println!("sent {}", missing.key),
        Err(other) => println!("not sent {other}"),
    }
    let io = io::Error::other(Missing { key: 10 });
    println!(
        "io {:?} {:?}",
        io.get_ref()
            .and_then(|inner| inner.downcast_ref::<Missing>()),
        io.get_ref().map(|inner| inner.is::<Wrapped<u8>>())
    );
    let mut owned = io::Error::other(Missing { key: 11 });
    if let Some(missing) = owned
        .get_mut()
        .and_then(|inner| inner.downcast_mut::<Missing>())
    {
        missing.key = 110;
    }
    println!("owned {owned}");
    if let Some(inner) = owned.into_inner() {
        println!(
            "inner {:?}",
            inner.downcast::<Missing>().map(|missing| missing.key).ok()
        );
    }
    let invalid = CString::new(vec![0xff, b'a']).map(CString::into_string);
    if let Ok(Err(error)) = invalid
        && let Some(source) = error.source()
    {
        println!(
            "utf8 {} {}",
            source.is::<std::str::Utf8Error>(),
            source
                .downcast_ref::<std::str::Utf8Error>()
                .map_or(0, |utf8| utf8.valid_up_to())
        );
    }
}
