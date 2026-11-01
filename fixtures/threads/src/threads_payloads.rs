//! A panic's payload that owns a value with a destructor: dropped where whoever holds it drops
//! it, moved out by a downcast, carried on by `resume_unwind`, handed to a join, dropped with a
//! thread's packet where nothing joins the thread, and dropped as the process ends where it ends
//! the entry.

use std::panic;
use std::thread;
use std::time::Duration;

/// A value whose drop says which it was.
struct Noisy(u32);

impl Drop for Noisy {
    fn drop(&mut self) {
        println!("drop noisy {}", self.0);
    }
}

/// Reports the panic of a thread spawned with a name by that name and the `Noisy` its payload
/// holds, which the hook reads by reference and never drops. The thread that calls in is `main`
/// natively and has no name in the island, so it reports nothing, as the probe's hook does.
fn report_named() {
    panic::set_hook(Box::new(|info| {
        let current = thread::current();
        let Some(name) = current.name().filter(|name| *name != "main") else {
            return;
        };
        let noisy = info.payload().downcast_ref::<Noisy>().map(|noisy| noisy.0);
        eprintln!("thread {name} panicked holding noisy {noisy:?}");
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

/// The payload `catch_unwind` gives, dropped: the value drops with it.
pub fn dropped_payload() -> bool {
    let caught = panic::catch_unwind(|| -> u32 { panic::panic_any(Noisy(1)) });
    println!("caught noisy 1");
    let failed = caught.is_err();
    drop(caught);
    println!("after dropping the payload of noisy 1");
    failed
}

/// A downcast to the payload's type moves the value out: it drops where the program drops the
/// box it moved into, and the payload drops nothing.
pub fn downcast_payload() -> u32 {
    let payload = panic::catch_unwind(|| -> u32 { panic::panic_any(Noisy(2)) }).unwrap_err();
    let value = match payload.downcast::<Noisy>() {
        Ok(noisy) => {
            println!("downcast noisy {}", noisy.0);
            noisy.0
        }
        Err(other) => {
            println!("not a noisy, a string {}", other.is::<String>());
            0
        }
    };
    println!("after the downcast value dropped");
    value
}

/// A downcast to another type gives the box back, whose drop drops the value.
pub fn failed_downcast() -> bool {
    let payload = panic::catch_unwind(|| -> u32 { panic::panic_any(Noisy(3)) }).unwrap_err();
    match payload.downcast::<String>() {
        Ok(text) => {
            println!("a string {text}");
            false
        }
        Err(payload) => {
            let held = payload.downcast_ref::<Noisy>().map(|noisy| noisy.0);
            println!("given back holding noisy {held:?}");
            drop(payload);
            println!("after dropping the box given back");
            true
        }
    }
}

/// A payload `resume_unwind` carries on is the same value, caught again and dropped there.
pub fn resumed() -> Option<u32> {
    let second = panic::catch_unwind(|| -> u32 {
        let first = panic::catch_unwind(|| -> u32 { panic::panic_any(Noisy(4)) }).unwrap_err();
        println!("caught noisy 4 once");
        panic::resume_unwind(first)
    })
    .unwrap_err();
    let held = second.downcast_ref::<Noisy>().map(|noisy| noisy.0);
    println!("caught noisy 4 again");
    drop(second);
    println!("after dropping the resumed payload");
    held
}

/// A thread that panics with a value hands it to its join, and it drops where the program drops
/// what the join gave.
pub fn joined_payload() -> u32 {
    reported(|| {
        let joined = thread::Builder::new()
            .name("joined".to_owned())
            .spawn(|| -> u32 { panic::panic_any(Noisy(5)) })
            .unwrap()
            .join();
        let held = match &joined {
            Ok(value) => *value,
            Err(payload) => payload.downcast_ref::<Noisy>().map_or(0, |noisy| noisy.0),
        };
        println!("joined, holding noisy {held}");
        drop(joined);
        println!("after dropping what the join gave");
        held
    })
}

/// Threads nothing joins: the payload drops with the thread's packet, which the handle lets go
/// of last once the thread has ended, and which a scope waits for, whichever lets go of it last.
pub fn unjoined_payloads() -> bool {
    reported(|| {
        let finished = thread::Builder::new()
            .name("finished".to_owned())
            .spawn(|| -> u32 { panic::panic_any(Noisy(6)) })
            .unwrap();
        while !finished.is_finished() {
            thread::sleep(Duration::from_millis(1));
        }
        println!("noisy 6's thread finished");
        drop(finished);
        println!("after letting go of noisy 6's thread");
        let scoped = panic::catch_unwind(|| {
            thread::scope(|scope| {
                let handle = thread::Builder::new()
                    .name("scoped".to_owned())
                    .spawn_scoped(scope, || -> u32 { panic::panic_any(Noisy(7)) })
                    .unwrap();
                drop(handle);
            });
        });
        println!("after the scope of noisy 7");
        scoped.is_err()
    })
}

pub fn main() {
    println!("dropped payload, caught {}", dropped_payload());
    println!("downcast gave {}", downcast_payload());
    println!("failed downcast gave the box back {}", failed_downcast());
    println!("resumed held {:?}", resumed());
    println!("joined held {}", joined_payload());
    println!("unjoined, the scope panicked {}", unjoined_payloads());
}

/// A payload that ends the entry is dropped as the process ends, after its panic is reported.
pub fn panic_case_uncaught() {
    println!("panicking with noisy 8");
    panic::panic_any(Noisy(8));
}
