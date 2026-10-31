//! What a bound by `Iterator` or `Future` gives, dropped by generic code that cannot know its
//! type: each item a loop takes, an item read and left, and a future's output, as a panic
//! unwinds too.

use std::future::Future;
use std::pin::pin;
use std::task::{Context, Poll, Waker};

struct Noisy(u32);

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

fn count<I: Iterator>(iterator: I) -> usize {
    let mut seen = 0;
    for _item in iterator {
        seen += 1;
        println!("seen {seen}");
    }
    seen
}

fn first_left<I: Iterator>(mut iterator: I) {
    let first = iterator.next();
    println!("has first {}", first.is_some());
}

fn awaited_then_left<F: Future>(future: F) {
    let _output = block_on(future);
    println!("awaited");
}

fn left_while_panicking<F: Future>(future: F) {
    let _output = block_on(future);
    panic!("after the output");
}

async fn made(value: u32) -> Noisy {
    Noisy(value)
}

pub fn main() {
    println!("counted {}", count(vec![Noisy(1), Noisy(2)].into_iter()));
    first_left(vec![Noisy(3), Noisy(4)].into_iter());
    awaited_then_left(made(5));
    let kept = block_on(made(6));
    println!("kept {}", kept.0);
    println!("end");
}

pub fn panic_case_output_dropped_as_it_unwinds() {
    left_while_panicking(made(7));
}
