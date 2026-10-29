//! Rust's futures on the main thread: what an operation Swift awaits gives, and the futures the
//! main run loop polls.

use std::future::Future;
use std::marker::PhantomData;
use std::pin::Pin;
use std::task::{Context, Poll};

use crate::apple::host::{Absent, Error, MainThread};

/// What an operation Swift awaits gives once it has: the first poll starts it as a task of the
/// main actor's, which wakes the waker of the latest poll once it has given, and a drop before
/// then cancels the task. It stays on the main thread, which polls it.
#[cfg_attr(rydshift, rydshift_tool::apple(pending))]
pub struct Pending<T> {
    absent: Absent,
    gives: PhantomData<T>,
    local: PhantomData<*const ()>,
}

/// The drop cancels the task where it has not given yet.
impl<T> Drop for Pending<T> {
    fn drop(&mut self) {
        match self.absent {}
    }
}

impl<T> Future for Pending<T> {
    type Output = T;

    fn poll(self: Pin<&mut Self>, context: &mut Context<'_>) -> Poll<T> {
        let _ = (context, &self.gives, &self.local);
        match self.absent {}
    }
}

/// Polls `future` on the main run loop until it is ready, each wake of its waker polling it again
/// there, and drops it once it is. A panic in a poll ends the process, as one that leaves `main`
/// does.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(function = "RydshiftApple.spawnLocal(_:)", main_actor)
)]
pub fn spawn_local<F: Future<Output = ()> + 'static>(main: MainThread, future: F) {
    drop(future);
    main.never()
}

/// A future ready once `seconds` have passed from its first poll, or with the error of a task
/// cancelled before they have: Swift's `Task.sleep(for:)`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(function = "RydshiftApple.sleep(seconds:)", main_actor, async, throws)
)]
pub fn sleep(main: MainThread, seconds: f64) -> Pending<Result<(), Error>> {
    let _ = seconds;
    main.never()
}
