//! Closures the platform calls: queued on the main run loop, which may call them from another
//! thread, so each call hops to the main thread before Rust runs, in the order they were made.
//! What a closure owns is dropped when the platform lets go of it.

use rydshift::apple::foundation::{Date, RunLoop};
use rydshift::apple::host::Platform;

struct Noisy(&'static str);

impl Drop for Noisy {
    fn drop(&mut self) {
        println!("drop {}", self.0);
    }
}

/// The name of `noisy`, read through the whole value, so a closure that calls it captures all of it.
fn name(noisy: &Noisy) -> &'static str {
    noisy.0
}

pub fn main() {
    let Some(platform) = Platform::detect() else {
        return;
    };
    let run_loop = RunLoop::main(platform);
    // Each closure counts its own calls: `move` copies `count` into it.
    let mut count = 0;
    for label in ["first", "second"] {
        let held = Noisy(label);
        run_loop.perform(Box::new(move || {
            count += 1;
            println!("ran {} {count}", name(&held));
        }));
        println!("queued {label}");
        run_loop.run_until(&Date::with_time_interval_since_now(platform, 0.2));
    }
    println!("done {count}");
}

/// A panic in a closure the platform calls has no Rust frame to unwind into, and ends the process
/// as one that leaves `main` does.
pub fn panic_case_callback() {
    let Some(platform) = Platform::detect() else {
        return;
    };
    let run_loop = RunLoop::main(platform);
    run_loop.perform(Box::new(|| panic!("the callback panicked")));
    println!("queued");
    run_loop.run_until(&Date::with_time_interval_since_now(platform, 0.2));
    println!("not reached");
}
