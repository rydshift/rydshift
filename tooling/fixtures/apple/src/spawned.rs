//! Futures the main run loop polls: `spawn_local` polls one once the run loop comes to it, again
//! each time its waker wakes, and drops it once it is ready. A panic in one ends the process, as
//! one that leaves `main` does.

use rydshift::apple::foundation::{Date, RunLoop};
use rydshift::apple::host::{MainThread, Platform};
use rydshift::apple::task::{sleep, spawn_local};

struct Noisy(&'static str);

impl Drop for Noisy {
    fn drop(&mut self) {
        println!("drop {}", self.0);
    }
}

/// The name of `noisy`, read through the whole value, so a future that calls it owns all of it.
fn name(noisy: &Noisy) -> &'static str {
    noisy.0
}

pub fn main() {
    let (Some(platform), Some(main)) = (Platform::detect(), MainThread::detect()) else {
        return;
    };
    let run_loop = RunLoop::main(platform);
    let held = Noisy("spawned");
    spawn_local(main, async move {
        println!("started {}", name(&held));
        let slept = sleep(main, 0.01).await;
        println!("woken {}", slept.is_ok());
    });
    println!("spawned");
    run_loop.run_until(&Date::with_time_interval_since_now(platform, 0.2));
    println!("ran");
}

pub fn panic_case_spawned() {
    let (Some(platform), Some(main)) = (Platform::detect(), MainThread::detect()) else {
        return;
    };
    let run_loop = RunLoop::main(platform);
    spawn_local(main, async move {
        sleep(main, 0.01).await.ok();
        panic!("the spawned future panicked");
    });
    println!("spawned");
    run_loop.run_until(&Date::with_time_interval_since_now(platform, 0.2));
    println!("not reached");
}
