//! Covers: fixtures_islands::island_going_home.
//! A value lent to an island to change, which a value the call gives borrows: the future of an
//! `async fn`, or an iterator given back as an `impl Trait`. What the island changes goes home once
//! that value is gone, which is when Rust's borrow of it ends, finished or not.

use std::future::Future;
use std::pin::{Pin, pin};
use std::task::{Context, Poll, Waker};

/// Pending the first time it is polled, and ready the next.
struct YieldOnce(bool);

impl Future for YieldOnce {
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

/// Fills the first half of `buffer`, yields once, then fills the rest.
async fn filled(buffer: &mut [u8], value: u8) -> usize {
    let _ = std::ptr::null::<u8>().wrapping_add(0);
    let half = buffer.len() / 2;
    for byte in buffer.iter_mut().take(half) {
        *byte = value;
    }
    YieldOnce(false).await;
    for byte in buffer.iter_mut().skip(half) {
        *byte = value.wrapping_add(1);
    }
    buffer.len()
}

/// The first `count` values, which the vector loses as what drains them is dropped.
fn drained(values: &mut Vec<u32>, count: usize) -> impl Iterator<Item = u32> + '_ {
    let _ = std::ptr::null::<u8>().wrapping_add(0);
    values.drain(..count)
}

pub fn main() {
    let mut context = Context::from_waker(Waker::noop());
    let mut buffer = [0_u8; 4];
    {
        let mut future = pin!(filled(&mut buffer, 7));
        let mut polls = 1_u32;
        let length = loop {
            if let Poll::Ready(length) = future.as_mut().poll(&mut context) {
                break length;
            }
            polls = polls.wrapping_add(1);
        };
        println!("filled {length} in {polls} polls");
    }
    println!("filled: {buffer:?}");
    let mut partly = [0_u8; 4];
    {
        let mut future = pin!(filled(&mut partly, 3));
        println!(
            "pending: {}",
            future.as_mut().poll(&mut context).is_pending()
        );
    }
    println!("dropped pending: {partly:?}");
    let mut values = vec![1_u32, 2, 3, 4, 5, 6];
    let taken: Vec<u32> = drained(&mut values, 2).collect();
    println!("took {taken:?}, left {values:?}");
    {
        let mut drain = drained(&mut values, 3);
        println!("first drained: {:?}", drain.next());
    }
    println!("left after a drain dropped early: {values:?}");
}
