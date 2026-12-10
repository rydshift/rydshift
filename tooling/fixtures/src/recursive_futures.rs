//! Async functions that await themselves, and each other, through a box: a future that holds a
//! future of its own kind, which Rust lays out by breaking the cycle at the box. Each level holds
//! a value with a destructor across its await, and a future dropped while suspended drops every
//! level it reached, innermost first.

use std::pin::Pin;
use std::task::{Context, Poll, Waker};

struct Noisy(u32);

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

async fn countdown(depth: u32) -> u32 {
    let held = Noisy(depth);
    if depth == 0 {
        Yield(false).await;
        return 0;
    }
    let below = Box::pin(countdown(depth - 1)).await;
    below + held.0
}

async fn even(depth: u32) -> bool {
    let _held = Noisy(depth + 100);
    if depth == 0 {
        return true;
    }
    Box::pin(odd(depth - 1)).await
}

async fn odd(depth: u32) -> bool {
    if depth == 0 {
        return false;
    }
    Box::pin(even(depth - 1)).await
}

/// Holds nothing with a destructor but the box of itself.
async fn bare(depth: u32) -> u32 {
    if depth == 0 {
        Yield(false).await;
        return 1;
    }
    Box::pin(bare(depth - 1)).await * 2
}

pub async fn main() {
    println!("countdown {}", countdown(3).await);
    println!("even {} {}", even(4).await, even(3).await);
    println!("bare {}", bare(5).await);
    let mut context = Context::from_waker(Waker::noop());
    let mut future = Box::pin(countdown(2));
    println!(
        "pending {}",
        future.as_mut().poll(&mut context).is_pending()
    );
    drop(future);
    let mut future = Box::pin(bare(3));
    println!(
        "pending {}",
        future.as_mut().poll(&mut context).is_pending()
    );
    drop(future);
    println!("end");
}
