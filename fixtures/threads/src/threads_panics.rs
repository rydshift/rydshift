//! A panic on a thread: its `join` gives the payload, a lock it held is poisoned, and one that
//! reaches the caller unwinds there as any panic does.

use std::panic;
use std::sync::{Arc, Mutex};
use std::thread;

/// Reports the panic of a thread spawned with a name by that name and its message, which a
/// native run and the island's both print alike. The thread that calls in is `main` natively
/// and has no name in the island, so it reports nothing, as the probe's hook does.
fn report_named() {
    panic::set_hook(Box::new(|info| {
        let current = thread::current();
        let Some(name) = current.name().filter(|name| *name != "main") else {
            return;
        };
        let message = info
            .payload()
            .downcast_ref::<&str>()
            .map(|message| (*message).to_owned())
            .or_else(|| info.payload().downcast_ref::<String>().cloned());
        eprintln!("thread {name} panicked: {message:?}");
    }));
}

/// Runs `body` with `report_named` the hook, and the hook it found after.
fn reported<T>(body: impl FnOnce() -> T) -> T {
    let previous = panic::take_hook();
    report_named();
    let value = body();
    panic::set_hook(previous);
    value
}

/// The message a thread that panics gives its `join`.
pub fn joined_message(code: u32) -> String {
    reported(|| {
        let joined = thread::Builder::new()
            .name("failing".to_owned())
            .spawn(move || -> u32 { panic!("thread failed with {code}") })
            .unwrap()
            .join();
        match joined {
            Ok(value) => format!("returned {value}"),
            Err(payload) => payload
                .downcast_ref::<String>()
                .cloned()
                .unwrap_or_else(|| "no message".to_owned()),
        }
    })
}

/// Whether a lock a thread held when it panicked is poisoned, and what it still holds.
pub fn poisoned(value: u32) -> (bool, u32) {
    reported(|| {
        let lock = Arc::new(Mutex::new(value));
        let held = Arc::clone(&lock);
        let joined = thread::Builder::new()
            .name("holder".to_owned())
            .spawn(move || {
                let mut guard = held.lock().unwrap();
                *guard += 1;
                panic!("panicked holding the lock");
            })
            .unwrap()
            .join();
        let inner = match lock.lock() {
            Ok(guard) => *guard,
            Err(poisoned) => *poisoned.into_inner(),
        };
        (joined.is_err() && lock.is_poisoned(), inner)
    })
}

/// A scoped thread that panics makes the scope panic once every thread of it is joined.
pub fn scope_panics() -> u32 {
    report_named();
    thread::scope(|scope| {
        thread::Builder::new()
            .name("scoped".to_owned())
            .spawn_scoped(scope, || panic!("the scoped thread panicked"))
            .unwrap();
        7
    })
}

/// The panic of a thread, unwrapped where it is joined.
pub fn unwrapped() -> u32 {
    report_named();
    thread::Builder::new()
        .name("joined".to_owned())
        .spawn(|| -> u32 { panic!("the joined thread panicked") })
        .unwrap()
        .join()
        .unwrap()
}

pub fn main() {
    println!("joined message {:?}", joined_message(3));
    println!("poisoned {:?}", poisoned(10));
}

pub fn panic_case_scope() {
    println!("scope gave {}", scope_panics());
}

pub fn panic_case_unwrapped() {
    println!("unwrapped {}", unwrapped());
}
