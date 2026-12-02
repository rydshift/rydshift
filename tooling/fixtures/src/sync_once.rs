//! `std::sync::Once`: a closure run the first time it is asked for and never again, a closure the
//! `Once` drops uncalled, `ONCE_INIT`, a closure that panics poisoning it, `call_once_force` told
//! whether it was poisoned, waiting on one that completed, its `Debug` and `Default`, and each
//! panic of a poisoned one.

use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::{Once, OnceState};

static STARTED: Once = Once::new();

#[expect(
    deprecated,
    reason = "the fixture holds the constant `Once::new` replaced"
)]
static INITIAL: Once = std::sync::ONCE_INIT;

/// Says when it is dropped.
struct Noisy(&'static str);

impl Drop for Noisy {
    fn drop(&mut self) {
        println!("dropped {}", self.0);
    }
}

fn start(by: &str) {
    STARTED.call_once(|| println!("started by {by}"));
}

fn runs_once() {
    start("first");
    start("second");
    println!("started {}", STARTED.is_completed());
    INITIAL.call_once(|| println!("the initial once runs"));
    println!("initial {}", INITIAL.is_completed());
    let once = Once::new();
    println!("{once:?} {}", once.is_completed());
    let held = Noisy("held");
    once.call_once(move || println!("ran with {}", held.0));
    let unused = Noisy("unused");
    once.call_once(move || println!("never with {}", unused.0));
    println!("after the second call");
    once.wait();
    once.wait_force();
    let forced = Noisy("forced");
    once.call_once_force(move |state| println!("never forced {} {state:?}", forced.0));
    println!("{once:?} {}", once.is_completed());
    println!("default {}", Once::default().is_completed());
}

fn told(state: &OnceState) {
    println!("{state:?} {}", state.is_poisoned());
}

fn poisoning() {
    let once = Once::new();
    let caught = catch_unwind(AssertUnwindSafe(|| {
        once.call_once(|| panic!("in the closure"));
    }));
    println!(
        "caught {} completed {}",
        caught.is_err(),
        once.is_completed()
    );
    let refused = catch_unwind(AssertUnwindSafe(|| {
        let refused = Noisy("refused");
        once.call_once(move || println!("never with {}", refused.0));
    }));
    println!("refused {}", refused.is_err());
    once.call_once_force(told);
    println!("completed {}", once.is_completed());
    once.wait();
    let fresh = Once::new();
    fresh.call_once_force(told);
    let forced = Once::new();
    let again = catch_unwind(AssertUnwindSafe(|| {
        forced.call_once_force(|state| {
            told(state);
            panic!("in the forced closure");
        });
    }));
    println!("again {}", again.is_err());
    forced.call_once_force(told);
}

pub fn main() {
    runs_once();
    poisoning();
}

/// A poisoned `Once` refuses `call_once` at its caller, and drops the closure as it unwinds.
pub fn panic_case_call_once_poisoned() {
    let once = Once::new();
    let caught = catch_unwind(AssertUnwindSafe(|| {
        once.call_once(|| panic!("first"));
    }));
    println!("{}", caught.is_err());
    let refused = Noisy("refused");
    once.call_once(move || println!("never with {}", refused.0));
}

/// Waiting on a poisoned `Once` panics.
pub fn panic_case_wait_poisoned() {
    let once = Once::new();
    let caught = catch_unwind(AssertUnwindSafe(|| {
        once.call_once(|| panic!("first"));
    }));
    println!("{}", caught.is_err());
    once.wait();
}
