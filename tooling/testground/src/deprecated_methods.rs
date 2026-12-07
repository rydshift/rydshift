//! Covers: fixtures::deprecated_error_methods, fixtures::eq_assertions.
//! The deprecated methods a program may still write and call: `Error::description` and
//! `Error::cause`, of impls that write their own or leave them to the defaults, behind a box, a
//! reference, an `io::Error`, a `TryLockError` and a trait object; and
//! `Eq::assert_receiver_is_total_eq`, which runs only where a program's impl writes its own,
//! reached on the type and through bounds, and not through a reference.

use std::error::Error;
use std::fmt;
use std::io;
use std::panic::{self, AssertUnwindSafe};
use std::sync::{Mutex, TryLockError};

#[derive(Debug)]
struct Inner;

impl fmt::Display for Inner {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("inner")
    }
}

impl Error for Inner {}

#[derive(Debug)]
struct Sourced(Inner);

impl fmt::Display for Sourced {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("sourced")
    }
}

impl Error for Sourced {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        Some(&self.0)
    }
}

#[derive(Debug)]
struct Legacy(Inner);

impl fmt::Display for Legacy {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("legacy")
    }
}

impl Error for Legacy {
    fn description(&self) -> &str {
        "a legacy error"
    }

    fn cause(&self) -> Option<&dyn Error> {
        println!("legacy gives its cause");
        Some(&self.0)
    }
}

#[expect(deprecated, reason = "the case calls the deprecated methods")]
fn described<E: Error + ?Sized>(label: &str, error: &E) {
    println!(
        "{label}: {} / {:?} / {:?}",
        error.description(),
        error.cause().map(ToString::to_string),
        error.source().map(ToString::to_string)
    );
}

fn errors() {
    described("inner", &Inner);
    described("sourced", &Box::new(Sourced(Inner)));
    described("legacy", &&Legacy(Inner));
    let object: Box<dyn Error + Send + Sync> = Box::new(Legacy(Inner));
    described("object", &*object);
    described("io", &io::Error::other(Legacy(Inner)));
    described("io sourced", &io::Error::other(Sourced(Inner)));
    described("io kind", &io::Error::from(io::ErrorKind::PermissionDenied));
    let mutex = Mutex::new(1);
    {
        let _held = mutex.lock();
        if let Err(error) = mutex.try_lock() {
            described("blocked", &error);
        }
    }
    let hook = panic::take_hook();
    panic::set_hook(Box::new(|_| {}));
    let unwound = panic::catch_unwind(AssertUnwindSafe(|| {
        let _guard = mutex.lock();
        panic!("poisoned");
    }));
    panic::set_hook(hook);
    println!("unwound {}", unwound.is_err());
    if let Err(error @ TryLockError::Poisoned(_)) = mutex.try_lock() {
        described("poisoned", &error);
    }
}

#[derive(PartialEq, Debug)]
struct Asserting(i8);

#[expect(
    internal_eq_trait_method_impls,
    reason = "the case holds a hand-written impl of the method"
)]
impl Eq for Asserting {
    fn assert_receiver_is_total_eq(&self) {
        println!("asserting {}", self.0);
    }
}

impl PartialOrd for Asserting {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Asserting {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.0.cmp(&other.0)
    }
}

#[expect(deprecated, reason = "the case calls the deprecated method")]
fn asserted<T: Eq>(value: &T) {
    value.assert_receiver_is_total_eq();
}

#[expect(deprecated, reason = "the case calls the deprecated method")]
fn ordered<T: Ord>(value: &T) {
    value.assert_receiver_is_total_eq();
    asserted(value);
}

#[expect(deprecated, reason = "the case calls the deprecated method")]
fn assertions() {
    Asserting(1).assert_receiver_is_total_eq();
    asserted(&Asserting(2));
    ordered(&Asserting(3));
    asserted(&&Asserting(4));
    asserted(&[Asserting(5)]);
    asserted(&'c');
    "text".assert_receiver_is_total_eq();
}

pub fn main() {
    errors();
    assertions();
}
