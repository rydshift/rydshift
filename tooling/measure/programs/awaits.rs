//! Futures awaited in loops: what each `.await` costs, ready at once and pending first.

use std::future::{Future, ready};
use std::pin::{Pin, pin};
use std::task::{Context, Poll, Waker};

/// A future pending `count` times before it is ready with `value`.
struct Later {
    count: u32,
    value: u32,
}

impl Future for Later {
    type Output = u32;

    fn poll(mut self: Pin<&mut Self>, context: &mut Context<'_>) -> Poll<u32> {
        if self.count == 0 {
            return Poll::Ready(self.value);
        }
        self.count -= 1;
        context.waker().wake_by_ref();
        Poll::Pending
    }
}

/// Polls `future` until it is ready, with a waker that does nothing.
fn block_on<F: Future>(future: F) -> F::Output {
    let mut future = pin!(future);
    let mut context = Context::from_waker(Waker::noop());
    loop {
        if let Poll::Ready(value) = future.as_mut().poll(&mut context) {
            return value;
        }
    }
}

async fn ready_sum(rounds: u32) -> u32 {
    let mut total: u32 = 0;
    for index in 0..rounds {
        total = total.wrapping_add(ready(index).await);
    }
    total
}

async fn pending_sum(rounds: u32) -> u32 {
    let mut total: u32 = 0;
    for index in 0..rounds {
        total = total.wrapping_add(Later { count: 2, value: index }.await);
    }
    total
}

pub fn awaits_ready() -> u32 {
    block_on(ready_sum(20_000))
}

pub fn awaits_pending() -> u32 {
    block_on(pending_sum(10_000))
}
