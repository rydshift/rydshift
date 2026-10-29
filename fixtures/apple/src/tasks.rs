//! What Swift awaits, as a Rust future: the first poll starts it as a task of the main actor's,
//! whose waker wakes the entry's poll once it has given, and a drop before then cancels it, or
//! never starts it where the future was never polled.

use std::pin::pin;
use std::task::{Context, Waker};

use rydshift::apple::host::MainThread;
use rydshift::apple::task::sleep;

pub async fn main() {
    let Some(main) = MainThread::detect() else {
        return;
    };
    println!("before");
    let slept = sleep(main, 0.01).await;
    println!("slept {}", slept.is_ok());

    drop(sleep(main, 10.0));
    println!("dropped before its first poll");

    let mut started = pin!(sleep(main, 10.0));
    let mut context = Context::from_waker(Waker::noop());
    println!(
        "pending {}",
        started.as_mut().poll(&mut context).is_pending()
    );
    println!("cancelled as it is dropped");
}
