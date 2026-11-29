use std::future::Future;
use std::pin::pin;
use std::task::{Context, Poll, Waker};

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

async fn takes(value: Noisy) -> usize {
    println!("in takes {}", value.0);
    value.0.len()
}

fn make(label: &'static str) -> impl Future<Output = usize> {
    let captured = Noisy(label);
    async move {
        let local = Noisy("local");
        println!("body {} {}", captured.0, local.0);
        captured.0.len()
    }
}

pub fn main() {
    let awaited = block_on(make("awaited"));
    println!("awaited {awaited}");
    let never = make("never");
    println!("made never");
    drop(never);
    println!("dropped never");
    let moved_in = Noisy("moved-in");
    let future = async move {
        let inner = moved_in;
        println!("inner {}", inner.0);
    };
    block_on(future);
    println!("after moved_in");
    let total = block_on(takes(Noisy("argument")));
    println!("total {total}");
    let unpolled = takes(Noisy("unpolled"));
    drop(unpolled);
    println!("end");
}
