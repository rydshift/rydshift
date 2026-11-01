//! A future polled again after its body panicked: Rust's coroutine is poisoned then, and each
//! poll after panics with "`async fn` resumed after panicking", an async block's as an `async
//! fn`'s. What the body held dropped as the panic unwound, so the poisoned future drops nothing
//! more. Each poll runs on a thread of its own, whose join gives what the poll panicked with.

use std::future::Future;
use std::panic;
use std::pin::Pin;
use std::task::{Context, Poll, Waker};
use std::thread;

/// Says when it is dropped.
struct Noisy(&'static str);

impl Drop for Noisy {
    fn drop(&mut self) {
        println!("drop {}", self.0);
    }
}

/// A future another thread polls.
type Shared = Pin<Box<dyn Future<Output = u32> + Send>>;

/// Runs `body` with a hook that reports nothing, and the hook it found after: each panic here is
/// caught by a join, and printed by what it gave.
fn silenced<T>(body: impl FnOnce() -> T) -> T {
    let previous = panic::take_hook();
    panic::set_hook(Box::new(|_| {}));
    let value = body();
    panic::set_hook(previous);
    value
}

/// Polls `future` once, with a waker that does nothing.
fn poll_once(future: &mut Shared) -> Poll<u32> {
    future
        .as_mut()
        .poll(&mut Context::from_waker(Waker::noop()))
}

/// What a poll on a thread of its own did, as its join gives it.
fn described(joined: thread::Result<Poll<u32>>) -> String {
    match joined {
        Ok(Poll::Ready(value)) => format!("ready with {value}"),
        Ok(Poll::Pending) => "pending".to_owned(),
        Err(payload) => match payload.downcast_ref::<&str>() {
            Some(message) => format!("panicked with the literal {message}"),
            None => match payload.downcast_ref::<String>() {
                Some(message) => format!("panicked with the string {message}"),
                None => "panicked with no text".to_owned(),
            },
        },
    }
}

async fn failing(held: Noisy) -> u32 {
    let local = Noisy("local of the async fn");
    println!("polled with {} and {}", held.0, local.0);
    panic!("the async fn panicked");
}

/// What the async block gives, which it never does.
fn block_failure() -> u32 {
    panic!("the async block panicked");
}

/// What the body of a future is.
pub enum Body {
    AsyncFn,
    AsyncBlock,
}

/// A future of `body`, which panics on its first poll, polled three times, each on a thread of
/// its own, then dropped.
pub fn poisoned(body: Body) {
    silenced(|| {
        let mut future: Shared = match body {
            Body::AsyncFn => Box::pin(failing(Noisy("argument of the async fn"))),
            Body::AsyncBlock => {
                let captured = Noisy("capture of the async block");
                Box::pin(async move {
                    let local = Noisy("local of the async block");
                    println!("polled with {} and {}", captured.0, local.0);
                    block_failure()
                })
            }
        };
        for attempt in ["first", "second", "third"] {
            let joined = thread::scope(|scope| scope.spawn(|| poll_once(&mut future)).join());
            println!("{attempt} poll: {}", described(joined));
        }
        drop(future);
        println!("after dropping the poisoned future");
    });
}

pub fn main() {
    poisoned(Body::AsyncFn);
    poisoned(Body::AsyncBlock);
}
