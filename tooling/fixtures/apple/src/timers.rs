//! Timers on the main run loop. A timeout whose guard is dropped first never runs; one that runs
//! drops what its closure owns as the call ends, since the call consumes it. An interval runs
//! until its guard is dropped, which drops its closure.

use rydshift::apple::foundation::{Date, RunLoop};
use rydshift::apple::host::{MainThread, Platform};
use rydshift::apple::timers::{Interval, Timeout};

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
    let (Some(platform), Some(main)) = (Platform::detect(), MainThread::detect()) else {
        return;
    };
    let run_loop = RunLoop::main(platform);
    let cancelled = Timeout::new(main, 0.01, Box::new(|| println!("not reached")));
    drop(cancelled);
    println!("cancelled");

    let held = Noisy("timeout");
    let timeout = Timeout::new(
        main,
        0.01,
        Box::new(move || println!("timeout {}", name(&held))),
    );
    run_loop.run_until(&Date::with_time_interval_since_now(platform, 0.2));
    drop(timeout);
    println!("after timeout");

    // The closure counts its own calls, and prints the first three of the many the window holds.
    let held = Noisy("interval");
    let mut ticks = 0;
    let interval = Interval::new(
        main,
        0.01,
        Box::new(move || {
            ticks += 1;
            if ticks <= 3 {
                println!("tick {ticks} {}", name(&held));
            }
        }),
    );
    run_loop.run_until(&Date::with_time_interval_since_now(platform, 0.2));
    drop(interval);
    println!("stopped");
    run_loop.run_until(&Date::with_time_interval_since_now(platform, 0.05));
    println!("done");
}
