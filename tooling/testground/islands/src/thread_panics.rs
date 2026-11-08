//! Covers: fixtures_threads::threads_panics, fixtures_threads::threads_payloads,
//! fixtures_threads::threads_closure_cleanup.
//! Panics on threads: a join gives the payload, a lock held is poisoned, a scope panics once
//! its threads are joined, and one unwrapped where it is joined unwinds there; a payload owning
//! a destructor, dropped where its holder drops it, moved out by a downcast, given back by a
//! failed one, carried on by `resume_unwind`, handed to a join, dropped with the packet of a
//! thread nothing joins, and dropped as the process ends; and closures a condition variable's
//! wait owns, dropped after the call and as it panics.

use std::panic;
use std::sync::{Arc, Condvar, Mutex};
use std::thread;
use std::time::Duration;

/// A value whose drop says which it was.
struct Noisy(u32);

impl Drop for Noisy {
    fn drop(&mut self) {
        println!("drop noisy {}", self.0);
    }
}

/// Reports the panic of a thread spawned with a name by that name, its message and the `Noisy`
/// its payload holds, read by reference. The thread that calls in is `main` natively and has no
/// name in the island, so it reports nothing, as the probe's hook does.
fn report_named() {
    panic::set_hook(Box::new(|info| {
        let current = thread::current();
        let Some(name) = current.name().filter(|name| *name != "main") else {
            return;
        };
        let payload = info.payload();
        let message = payload
            .downcast_ref::<&str>()
            .map(|message| (*message).to_owned())
            .or_else(|| payload.downcast_ref::<String>().cloned());
        eprintln!(
            "thread {name} panicked: {message:?} {:?}",
            payload.downcast_ref::<Noisy>().map(|noisy| noisy.0)
        );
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

fn joined_message(code: u32) -> String {
    reported(|| {
        match thread::Builder::new()
            .name("failing".to_owned())
            .spawn(move || -> u32 { panic!("thread failed with {code}") })
            .unwrap()
            .join()
        {
            Ok(value) => format!("returned {value}"),
            Err(payload) => payload
                .downcast_ref::<String>()
                .cloned()
                .unwrap_or_else(|| "no message".to_owned()),
        }
    })
}

fn poisoned(value: u32) -> (bool, u32) {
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

fn scope_panics() -> u32 {
    report_named();
    thread::scope(|scope| {
        thread::Builder::new()
            .name("scoped".to_owned())
            .spawn_scoped(scope, || panic!("the scoped thread panicked"))
            .unwrap();
        7
    })
}

fn unwrapped() -> u32 {
    report_named();
    thread::Builder::new()
        .name("joined".to_owned())
        .spawn(|| -> u32 { panic!("the joined thread panicked") })
        .unwrap()
        .join()
        .unwrap()
}

fn caught_payloads() -> (bool, u32, bool) {
    let caught = panic::catch_unwind(|| -> u32 { panic::panic_any(Noisy(1)) });
    println!("caught noisy 1");
    let failed = caught.is_err();
    drop(caught);
    println!("after dropping the payload of noisy 1");
    let payload = panic::catch_unwind(|| -> u32 { panic::panic_any(Noisy(2)) }).unwrap_err();
    let moved = match payload.downcast::<Noisy>() {
        Ok(noisy) => noisy.0,
        Err(other) => u32::from(other.is::<String>()),
    };
    println!("after the downcast value dropped");
    let payload = panic::catch_unwind(|| -> u32 { panic::panic_any(Noisy(3)) }).unwrap_err();
    let given_back = match payload.downcast::<String>() {
        Ok(text) => text.is_empty(),
        Err(payload) => {
            println!(
                "given back holding noisy {:?}",
                payload.downcast_ref::<Noisy>().map(|noisy| noisy.0)
            );
            drop(payload);
            println!("after dropping the box given back");
            true
        }
    };
    (failed, moved, given_back)
}

fn resumed() -> Option<u32> {
    let second = panic::catch_unwind(|| -> u32 {
        let first = panic::catch_unwind(|| -> u32 { panic::panic_any(Noisy(4)) }).unwrap_err();
        println!("caught noisy 4 once");
        panic::resume_unwind(first)
    })
    .unwrap_err();
    let held = second.downcast_ref::<Noisy>().map(|noisy| noisy.0);
    drop(second);
    println!("after dropping the resumed payload");
    held
}

fn thread_payloads() -> (u32, bool) {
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
        drop(joined);
        println!("after dropping what the join gave");
        let finished = thread::Builder::new()
            .name("finished".to_owned())
            .spawn(|| -> u32 { panic::panic_any(Noisy(6)) })
            .unwrap();
        while !finished.is_finished() {
            thread::sleep(Duration::from_millis(1));
        }
        drop(finished);
        println!("after letting go of noisy 6's thread");
        let scoped = panic::catch_unwind(|| {
            thread::scope(|scope| {
                drop(
                    thread::Builder::new()
                        .name("scoped".to_owned())
                        .spawn_scoped(scope, || -> u32 { panic::panic_any(Noisy(7)) })
                        .unwrap(),
                );
            });
        });
        println!("after the scope of noisy 7");
        (held, scoped.is_err())
    })
}

struct Capture(&'static str);

impl Drop for Capture {
    fn drop(&mut self) {
        println!("drop closure {}", self.0);
    }
}

fn waited() {
    let ready = Condvar::new();
    let slot = Mutex::new(3_u8);
    let capture = Capture("wait_while");
    let held = ready
        .wait_while(slot.lock().unwrap(), move |_held| {
            let _ = &capture;
            false
        })
        .unwrap();
    println!("waited {}", *held);
    drop(held);
    let capture = Capture("wait_timeout_while");
    let (_held, result) = ready
        .wait_timeout_while(slot.lock().unwrap(), Duration::ZERO, move |_held| {
            let _ = &capture;
            false
        })
        .unwrap();
    println!("timed out {}", result.timed_out());
}

pub fn main() {
    println!("{:?} {:?}", joined_message(3), poisoned(10));
    println!(
        "{:?} {:?} {:?}",
        caught_payloads(),
        resumed(),
        thread_payloads()
    );
    waited();
}

pub fn panic_case_scope() {
    println!("scope gave {}", scope_panics());
}

pub fn panic_case_unwrapped() {
    println!("unwrapped {}", unwrapped());
}

pub fn panic_case_uncaught() {
    println!("panicking with noisy 8");
    panic::panic_any(Noisy(8));
}

pub fn panic_case_condvar_wait_while_drops_closure() {
    let ready = Condvar::new();
    let slot = Mutex::new(0_u8);
    let capture = Capture("wait_while panic");
    let _held = ready.wait_while(slot.lock().unwrap(), move |_held| {
        let _ = &capture;
        panic!("wait_while closure panics");
    });
}

pub fn panic_case_condvar_wait_timeout_while_drops_closure() {
    let ready = Condvar::new();
    let slot = Mutex::new(0_u8);
    let capture = Capture("wait_timeout_while panic");
    let _held = ready.wait_timeout_while(slot.lock().unwrap(), Duration::ZERO, move |_held| {
        let _ = &capture;
        panic!("wait_timeout_while closure panics");
    });
}
