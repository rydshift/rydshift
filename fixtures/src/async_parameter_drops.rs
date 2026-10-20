//! An `async fn` takes apart its parameters when its future is first polled: what the patterns
//! bind drops as its body ends, a future dropped before it was polled drops the parameters it
//! holds whole, and one dropped while suspended drops what the patterns bound.

use std::pin::Pin;
use std::task::{Context, Poll, Waker};

struct Noisy(u8);

impl Drop for Noisy {
    fn drop(&mut self) {
        println!("drop {}", self.0);
    }
}

struct Pair {
    left: Noisy,
    right: Noisy,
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

async fn yielded() {
    Yield(false).await;
}

async fn awaited((left, _): (Noisy, Noisy), last: Noisy) -> u8 {
    println!("awaited {} {}", left.0, last.0);
    yielded().await;
    println!("resumed {}", left.0);
    left.0
}

async fn structured(Pair { right, .. }: Pair) -> u8 {
    yielded().await;
    println!("structured {}", right.0);
    right.0
}

pub async fn main() {
    println!("polled");
    println!("result {}", awaited((Noisy(0), Noisy(1)), Noisy(2)).await);
    let pair = Pair {
        left: Noisy(3),
        right: Noisy(4),
    };
    println!("pair {} {}", pair.left.0, pair.right.0);
    println!("result {}", structured(pair).await);
    println!("unpolled");
    let future = awaited((Noisy(10), Noisy(11)), Noisy(12));
    drop(future);
    println!("suspended");
    let mut future = Box::pin(awaited((Noisy(20), Noisy(21)), Noisy(22)));
    let mut context = Context::from_waker(Waker::noop());
    let polled = future.as_mut().poll(&mut context);
    println!("pending {}", matches!(polled, Poll::Pending));
    drop(future);
    println!("end");
}
