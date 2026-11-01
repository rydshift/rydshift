//@ backend: typescript
// What waits on or reaches across threads, and what catches or reports a panic, is not
// translated to TypeScript: each is an error where it is used, and a type of one where it is
// declared. A function that runs a thread is set aside for an island instead (`threads.rs`).
// A thread-local is the one thread's static, but for one whose value has a destructor, which
// Rust runs as the thread ends, and on the main thread only where the platform does at exit.

use std::sync::Condvar;
use std::sync::atomic::AtomicU64;
use std::sync::mpsc;

pub struct Loud;

impl Drop for Loud {
    fn drop(&mut self) {
        println!("dropped");
    }
}

thread_local! { static LOUD: Loud = Loud; }
//~^ ERROR rydshift: the TypeScript back end does not translate a `thread_local!` whose value has a destructor

pub fn heard() {
    LOUD.with(|_loud| {});
}

pub fn atomic() -> u64 {
    AtomicU64::new(42).into_inner()
    //~^ ERROR rydshift: the TypeScript back end does not translate atomics
}

pub fn held(_counter: &AtomicU64) {}
//~^ ERROR rydshift: the TypeScript back end does not translate atomics

pub fn notified() {
    Condvar::new().notify_all();
    //~^ ERROR rydshift: the TypeScript back end does not translate `Condvar`
}

pub fn channel() {
    let (_sender, _receiver) = mpsc::channel::<u32>();
    //~^ ERROR rydshift: the TypeScript back end does not translate the channels of `std::sync::mpsc`
}

pub fn caught() -> bool {
    std::panic::catch_unwind(|| 1).is_ok()
    //~^ ERROR rydshift: the TypeScript back end does not translate `catch_unwind`, `resume_unwind` or `panic_any`
}

pub fn hooked() {
    std::panic::set_hook(Box::new(|_| {}));
    //~^ ERROR rydshift: the TypeScript back end does not translate panic hooks
}
