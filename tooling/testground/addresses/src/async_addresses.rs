//! The addresses of what an async body holds and borrows: a variable of its own keeps its place
//! across a suspension, what it takes by value lies in the future and what it borrows where the
//! code around it holds that, also through a reference, an async block inside another, a closure
//! one makes and the bound of generic code.

use std::future::Future;
use std::ops::Deref;
use std::pin::{Pin, pin};
use std::ptr;
use std::task::{Context, Poll, Waker};

fn address<Held>(held: &Held) -> usize {
    ptr::from_ref(held).addr()
}

fn mutable_address(held: &mut u32) -> usize {
    ptr::from_mut(held).addr()
}

/// Suspends once.
struct Pause(bool);

impl Future for Pause {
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

fn run<Output>(future: impl Future<Output = Output>) -> Output {
    let mut future = pin!(future);
    let mut context = Context::from_waker(Waker::noop());
    loop {
        if let Poll::Ready(output) = future.as_mut().poll(&mut context) {
            return output;
        }
    }
}

async fn held() {
    let first = 1u32;
    let second = 2u32;
    let (at_first, at_second) = (address(&first), address(&second));
    Pause(false).await;
    println!(
        "held {} {} {}",
        address(&first) == at_first,
        address(&second) == at_second,
        at_first == at_second
    );
    let mut changed = first;
    let at_changed = mutable_address(&mut changed);
    changed += 1;
    Pause(false).await;
    println!(
        "changed {} {changed}",
        mutable_address(&mut changed) == at_changed
    );
}

async fn parameter(given: u32) -> bool {
    let at = address(&given);
    Pause(false).await;
    address(&given) == at
}

fn borrowed() {
    let outside = 5u32;
    let at = address(&outside);
    let referring = &outside;
    run(async {
        println!("borrowed {}", address(&outside) == at);
        Pause(false).await;
        println!("again {}", address(&outside) == at);
        println!("referring {}", address(referring) == at);
    });
    let mut changed = 6u32;
    let at = mutable_address(&mut changed);
    run(async {
        changed += 1;
        Pause(false).await;
        println!("lent {}", mutable_address(&mut changed) == at);
    });
    println!("after {changed}");
    // What a block takes by value is a copy of its own.
    let taken = run(async move {
        let inside = address(&outside);
        Pause(false).await;
        address(&outside) == inside && inside != at
    });
    println!("taken {taken}");
}

async fn nested() {
    let outer = 7u32;
    let at = address(&outer);
    let inner = async {
        let own = 8u32;
        let at_own = address(&own);
        Pause(false).await;
        println!(
            "nested {} {} {}",
            address(&outer) == at,
            address(&own) == at_own,
            at == at_own
        );
    };
    inner.await;
    let reads = |other: &u32| address(&outer) == at && address(other) != at;
    let other = 9u32;
    Pause(false).await;
    println!("closure {}", reads(&other));
}

async fn dereferenced<Row: Deref<Target = [u32]>>(row: Row) -> usize {
    let first = row.deref().first().map(address);
    Pause(false).await;
    let last = row.deref().last().map(address);
    last.zip(first)
        .map_or(0, |(last, first)| last.wrapping_sub(first))
}

pub fn main() {
    run(held());
    println!("parameter {}", run(parameter(3)));
    borrowed();
    run(nested());
    println!("dereferenced {}", run(dereferenced(vec![1u32, 2, 3])));
}
