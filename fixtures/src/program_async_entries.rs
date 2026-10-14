//! An entry may be an `async fn`: it runs as a program that blocks on its future, polling with
//! a waker that does nothing. What it awaits suspends it and is polled again, what it holds
//! across an await is dropped where it ends, and a panic after an await ends it.

use std::future::Future;
use std::pin::Pin;
use std::task::{Context, Poll};

struct Noisy(&'static str);

impl Drop for Noisy {
    fn drop(&mut self) {
        println!("drop {}", self.0);
    }
}

/// Pending a number of times before it is ready, waking itself each time.
struct Later {
    remaining: u8,
    polls: u8,
}

impl Future for Later {
    type Output = u8;

    fn poll(mut self: Pin<&mut Self>, context: &mut Context<'_>) -> Poll<u8> {
        self.polls += 1;
        if self.remaining == 0 {
            Poll::Ready(self.polls)
        } else {
            self.remaining -= 1;
            context.waker().wake_by_ref();
            Poll::Pending
        }
    }
}

fn later(remaining: u8) -> Later {
    Later {
        remaining,
        polls: 0,
    }
}

async fn doubled(value: u8) -> u8 {
    let held = Noisy("doubled");
    let polls = later(1).await;
    println!("doubled after {polls} polls, holding {}", held.0);
    value * 2
}

pub async fn main() {
    let first = Noisy("first");
    println!("start");
    let polls = later(3).await;
    println!("polled {polls} times");
    let value = doubled(21).await;
    println!("value {value}");
    let block = async {
        let inner = Noisy("block");
        later(2).await;
        inner.0.len()
    };
    println!("block {}", block.await);
    drop(first);
    println!("end");
}

pub async fn panic_case_after_an_await() {
    let _held = Noisy("held");
    let polls = later(2).await;
    let limit: u8 = "1".parse().unwrap_or(0);
    assert!(polls <= limit, "polled {polls} times");
}
