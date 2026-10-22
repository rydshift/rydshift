//! A binary that returns from `main` while a thread it spawned still runs: the process ends
//! with `main`, as Rust's does, and takes the thread with it.

use std::thread;
use std::time::Duration;

/// Starts a thread that would run for a long time.
fn detach() {
    thread::spawn(|| {
        thread::sleep(Duration::from_secs(600));
        println!("never printed");
    });
}

fn main() {
    detach();
    println!("main returns with a thread still running");
}
