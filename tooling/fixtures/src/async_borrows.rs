//! Borrows held in an async body's saved state: shared and mutable borrows of locals and fields,
//! borrows inside another value and a loop, and the drops of a suspended or panicking body.

use std::future::Future;
use std::pin::{Pin, pin};
use std::task::{Context, Poll, Waker};

/// Pending once, then ready, so a borrow live across it belongs to the future's suspended state.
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

struct Record {
    value: u32,
    other: u32,
}

struct Borrowed<'a> {
    value: &'a mut u32,
}

struct Noisy(&'static str);

impl Drop for Noisy {
    fn drop(&mut self) {
        println!("drop {}", self.0);
    }
}

fn block_on<F: Future>(future: F) -> F::Output {
    let mut future = pin!(future);
    let mut context = Context::from_waker(Waker::noop());
    loop {
        if let Poll::Ready(value) = future.as_mut().poll(&mut context) {
            return value;
        }
    }
}

async fn mutable_local() {
    let mut value = 3;
    let borrowed = &mut value;
    Yield(false).await;
    *borrowed += 4;
    println!("mutable local {value}");
}

async fn mutable_field() {
    let mut record = Record { value: 5, other: 9 };
    let borrowed = &mut record.value;
    Yield(false).await;
    *borrowed *= 2;
    println!("mutable field {} {}", record.value, record.other);
}

async fn shared_local() {
    let value = String::from("shared");
    let borrowed = &value;
    let length_before = borrowed.len();
    Yield(false).await;
    println!(
        "shared local {borrowed} {length_before} {} {}",
        borrowed.len(),
        value.len()
    );
}

async fn borrow_in_struct() {
    let mut value = 11;
    let held = Borrowed { value: &mut value };
    Yield(false).await;
    *held.value += 6;
    println!("borrow in struct {value}");
}

async fn borrowed_loop() {
    let mut total = 0;
    for amount in 1..=3 {
        let borrowed = &mut total;
        Yield(false).await;
        *borrowed += amount;
        println!("loop {amount} {borrowed}");
    }
    println!("loop total {total}");
}

async fn dropped_suspended() {
    let outer = Noisy("suspended outer");
    let mut value = 17;
    let borrowed = &mut value;
    let inner = Noisy("suspended inner");
    println!("before suspended {} {}", outer.0, borrowed);
    Yield(false).await;
    *borrowed += 1;
    println!("after suspended {} {}", inner.0, borrowed);
}

async fn panics_with_borrow() {
    let outer = Noisy("panic outer");
    let mut value = 23;
    let borrowed = &mut value;
    let inner = Noisy("panic inner");
    println!("before panic {} {}", outer.0, borrowed);
    Yield(false).await;
    *borrowed += 2;
    println!("panicking {} {}", inner.0, borrowed);
    panic!("panic with async borrow");
}

pub fn main() {
    block_on(mutable_local());
    block_on(mutable_field());
    block_on(shared_local());
    block_on(borrow_in_struct());
    block_on(borrowed_loop());

    let mut future = Box::pin(dropped_suspended());
    let mut context = Context::from_waker(Waker::noop());
    println!(
        "suspended pending {}",
        future.as_mut().poll(&mut context).is_pending()
    );
    drop(future);
    println!("dropped suspended");
}

pub fn panic_case_borrow_live_after_suspension() {
    block_on(panics_with_borrow());
}
