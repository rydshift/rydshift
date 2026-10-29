//! Async functions awaited one in another, where each `.await` is a point the body may suspend
//! at: in a sequence, a branch, a loop and a match, holding values with destructors across them,
//! which drop where their scopes end, after what was awaited. A future of the crate's suspends the
//! body that awaits it once, and a future dropped while suspended drops what it holds there.

use std::pin::Pin;
use std::task::{Context, Poll, Waker};

struct Noisy(&'static str);

impl Drop for Noisy {
    fn drop(&mut self) {
        println!("drop {}", self.0);
    }
}

/// Pending once, then ready: a point where the body suspends and resumes.
struct Yield(bool);

impl Future for Yield {
    type Output = ();

    fn poll(mut self: Pin<&mut Self>, context: &mut Context<'_>) -> Poll<()> {
        if self.0 {
            return Poll::Ready(());
        }
        self.0 = true;
        context.waker().wake_by_ref();
        Poll::Pending
    }
}

async fn suspended(name: &'static str) -> u32 {
    let held = Noisy(name);
    println!("before {}", held.0);
    Yield(false).await;
    println!("after {}", held.0);
    7
}

async fn add(left: u32, right: u32) -> u32 {
    let _held = Noisy("add");
    left + right
}

async fn sum_to(limit: u32) -> u32 {
    let _outer = Noisy("sum");
    let mut total = 0;
    let mut index = 0;
    loop {
        if index == limit {
            break;
        }
        total = add(total, index).await;
        index += 1;
    }
    total
}

async fn chosen(flag: bool) -> &'static str {
    let held = Noisy("chosen");
    let name = if flag {
        add(1, 2).await;
        "yes"
    } else {
        "no"
    };
    println!("chose {name} holding {}", held.0);
    name
}

async fn matched(value: Option<u32>) -> u32 {
    match value {
        Some(inner) => add(inner, 10).await,
        None => 0,
    }
}

pub async fn main() {
    println!("sum {}", sum_to(4).await);
    println!("{} {}", chosen(true).await, chosen(false).await);
    println!("matched {} {}", matched(Some(5)).await, matched(None).await);
    for limit in 0..3 {
        println!("for {limit} {}", sum_to(limit).await);
    }
    println!("suspended {}", suspended("awaited").await);
    let mut future = Box::pin(suspended("dropped"));
    let mut context = Context::from_waker(Waker::noop());
    let polled = future.as_mut().poll(&mut context);
    println!("pending {}", polled.is_pending());
    drop(future);
    println!("end");
}
