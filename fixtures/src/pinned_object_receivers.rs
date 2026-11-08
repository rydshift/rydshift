//! A trait object's method that takes its receiver pinned: `Pin<&mut Self>` and
//! `Pin<Box<Self>>` called through a pinned box of the object, and `Pin<&Self>` through a pin of
//! a shared reference to one.

use std::pin::Pin;

trait Step: Unpin {
    fn step(self: Pin<&mut Self>) -> u32;
    fn peek(self: Pin<&Self>) -> u32;
    fn finish(self: Pin<Box<Self>>) -> u32;
}

struct Counter(u32);

impl Drop for Counter {
    fn drop(&mut self) {
        println!("drop counter at {}", self.0);
    }
}

impl Step for Counter {
    fn step(mut self: Pin<&mut Self>) -> u32 {
        self.0 += 1;
        self.0
    }

    fn peek(self: Pin<&Self>) -> u32 {
        self.0 * 10
    }

    fn finish(self: Pin<Box<Self>>) -> u32 {
        println!("finishing at {}", self.0);
        self.0 + 100
    }
}

pub fn main() {
    let mut boxed: Pin<Box<dyn Step>> = Box::pin(Counter(0));
    println!("{}", boxed.as_mut().step());
    println!("{}", boxed.as_mut().step());
    let shared: &dyn Step = &Counter(7);
    println!("{}", Pin::new(shared).peek());
    println!("{}", boxed.finish());
    println!("done");
}
