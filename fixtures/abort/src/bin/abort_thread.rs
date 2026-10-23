//! A panic on a thread, where the profile aborts on one: the whole process ends, where Rust
//! that unwinds would hand the panic to the thread's `join`.

use std::thread;

/// Says when it is dropped.
struct Guard;

impl Drop for Guard {
    fn drop(&mut self) {
        println!("dropped the guard");
    }
}

/// Runs a thread that panics, and what its `join` gives, which aborting never reaches.
fn joined() -> u32 {
    let worker = thread::spawn(|| -> u32 { panic!("the worker gave up") });
    worker.join().unwrap_or(7)
}

fn main() {
    let _guard = Guard;
    println!("starting");
    println!("never printed: {}", joined());
}
