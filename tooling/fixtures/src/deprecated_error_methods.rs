//! `Error::description` and `Error::cause`, deprecated, through every kind of impl: a program's
//! that writes its own and one that leaves them to the trait's defaults, a box, a reference, an
//! `io::Error` holding a program's error, a `TryLockError` blocked and poisoned, a trait object,
//! and a bound.

use std::error::Error;
use std::fmt;
use std::io;
use std::panic::{self, AssertUnwindSafe};
use std::sync::{Mutex, TryLockError};

#[derive(Debug)]
struct Plain;

impl fmt::Display for Plain {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("plain")
    }
}

impl Error for Plain {}

#[derive(Debug)]
struct Wrapping(Plain);

impl fmt::Display for Wrapping {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("wrapping")
    }
}

impl Error for Wrapping {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        Some(&self.0)
    }
}

#[derive(Debug)]
struct Old(Plain);

impl fmt::Display for Old {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("old")
    }
}

impl Error for Old {
    fn description(&self) -> &str {
        "an old error"
    }

    fn cause(&self) -> Option<&dyn Error> {
        println!("old gives its cause");
        Some(&self.0)
    }
}

#[expect(deprecated, reason = "the fixture calls the deprecated methods")]
fn report<E: Error + ?Sized>(label: &str, error: &E) {
    println!(
        "{label}: {} | {:?} | {:?}",
        error.description(),
        error.cause().map(ToString::to_string),
        error.source().map(ToString::to_string)
    );
}

#[expect(deprecated, reason = "the fixture calls the deprecated methods")]
fn concrete() {
    let old = Old(Plain);
    println!(
        "{} {:?}",
        old.description(),
        old.cause().map(ToString::to_string)
    );
    let wrapping = Wrapping(Plain);
    println!(
        "{} {:?}",
        wrapping.description(),
        wrapping.cause().map(ToString::to_string)
    );
}

fn poisoned(mutex: &Mutex<u8>) {
    let hook = panic::take_hook();
    panic::set_hook(Box::new(|_| {}));
    let unwound = panic::catch_unwind(AssertUnwindSafe(|| {
        let _guard = mutex.lock();
        panic!("poisons the mutex");
    }));
    panic::set_hook(hook);
    println!("unwound {}", unwound.is_err());
}

pub fn main() {
    report("plain", &Plain);
    report("wrapping", &Wrapping(Plain));
    report("old", &Old(Plain));
    report("reference", &&Old(Plain));
    report("box", &Box::new(Wrapping(Plain)));
    report("boxed old", &Box::new(Old(Plain)));
    let object: Box<dyn Error> = Box::new(Old(Plain));
    report("object", &*object);
    let wrapped: Box<dyn Error + Send + Sync> = Box::new(Wrapping(Plain));
    report("sendable object", &*wrapped);
    report("io of old", &io::Error::other(Old(Plain)));
    report("io of wrapping", &io::Error::other(Wrapping(Plain)));
    report("io of a kind", &io::Error::from(io::ErrorKind::NotFound));
    let parsed = "x".parse::<u8>();
    if let Err(error) = parsed {
        report("parse", &error);
    }
    let mutex = Mutex::new(7);
    {
        let _held = mutex.lock();
        if let Err(error) = mutex.try_lock() {
            report("blocked", &error);
        }
    }
    poisoned(&mutex);
    match mutex.try_lock() {
        Err(error @ TryLockError::Poisoned(_)) => report("poisoned", &error),
        Err(TryLockError::WouldBlock) => println!("still blocked"),
        Ok(guard) => println!("not poisoned {}", *guard),
    }
    concrete();
}
