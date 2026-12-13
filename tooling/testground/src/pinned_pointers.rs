//! A pin of a pointer of the program's and of a shared pointer: dereferenced, pinned again by
//! `as_ref` and `as_mut`, and polled, each through the pointer's own `Deref` and `DerefMut`.

use std::cell::Cell;
use std::collections::hash_map::DefaultHasher;
use std::future::Future;
use std::hash::{Hash, Hasher};
use std::ops::{Deref, DerefMut};
use std::pin::Pin;
use std::rc::Rc;
use std::sync::Arc;
use std::task::{Context, Poll, Waker};

/// A pointer that counts what reaches through it.
struct Pointer<T> {
    held: Box<T>,
    read: Cell<u32>,
    written: u32,
}

impl<T> Pointer<T> {
    fn new(held: T) -> Self {
        Pointer {
            held: Box::new(held),
            read: Cell::new(0),
            written: 0,
        }
    }
}

impl<T> Deref for Pointer<T> {
    type Target = T;

    fn deref(&self) -> &T {
        self.read.set(self.read.get() + 1);
        &self.held
    }
}

impl<T> DerefMut for Pointer<T> {
    fn deref_mut(&mut self) -> &mut T {
        self.written += 1;
        &mut self.held
    }
}

impl<T> Drop for Pointer<T> {
    fn drop(&mut self) {
        println!("dropped {} {}", self.read.get(), self.written);
    }
}

#[derive(Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
struct Countdown {
    left: u8,
}

impl Future for Countdown {
    type Output = &'static str;

    fn poll(mut self: Pin<&mut Self>, _context: &mut Context<'_>) -> Poll<&'static str> {
        if self.left == 0 {
            return Poll::Ready("done");
        }
        self.left -= 1;
        Poll::Pending
    }
}

fn polled<F: Future + Unpin>(future: &mut F) -> Poll<F::Output> {
    Pin::new(future).poll(&mut Context::from_waker(Waker::noop()))
}

fn finished<F: Future + Unpin>(mut future: F) -> (u32, F::Output) {
    let mut polls = 1;
    loop {
        if let Poll::Ready(output) = polled(&mut future) {
            return (polls, output);
        }
        polls += 1;
    }
}

fn read<P: Deref<Target = Countdown>>(pointer: &P) -> u8 {
    pointer.left
}

fn written<P: DerefMut<Target = Countdown>>(pointer: &mut P, left: u8) -> u8 {
    pointer.left = left;
    pointer.left
}

fn pinned_read<P: Deref<Target = Countdown>>(pointer: &Pin<P>) -> u8 {
    pointer.as_ref().left + pointer.left
}

fn pinned_written<P: DerefMut<Target: Unpin + Future>>(pointer: &mut Pin<P>) -> bool {
    pointer
        .as_mut()
        .poll(&mut Context::from_waker(Waker::noop()))
        .is_pending()
}

fn largest<T: Ord + Hash>(first: T, second: T) -> (bool, T) {
    let digest = |value: &T| {
        let mut hasher = DefaultHasher::new();
        value.hash(&mut hasher);
        hasher.finish()
    };
    (digest(&first) == digest(&second), first.max(second))
}

pub fn main() {
    let mut pinned = Pin::new(Pointer::new(Countdown { left: 3 }));
    println!("{} {:?}", pinned.left, pinned.as_ref().get_ref());
    pinned.left += 1;
    pinned.as_mut().get_mut().left += 1;
    println!("{} {}", read(&pinned), written(&mut pinned, 2));
    println!("{} {}", pinned_read(&pinned), pinned_written(&mut pinned));
    println!("{:?} {}", polled(&mut pinned), pinned.left);
    println!("{:?}", finished(pinned));

    let mut direct = Pin::new(Pointer::new(Countdown { left: 1 }));
    let mut context = Context::from_waker(Waker::noop());
    println!("{:?}", Future::poll(Pin::new(&mut direct), &mut context));
    println!("{:?}", direct.as_mut().poll(&mut context));
    let inner = Pin::into_inner(direct);
    println!("{} {}", inner.read.get(), inner.written);

    let low = Pin::new(Pointer::new(Countdown { left: 4 }));
    let high = Pin::new(Pointer::new(Countdown { left: 5 }));
    println!("{} {} {:?}", low == high, low < high, low.cmp(&high));
    let (same, most) = largest(low, high);
    println!("{same} {}", most.left);

    let shared = Rc::pin(Countdown { left: 7 });
    let other = shared.clone();
    println!("{} {}", shared.as_ref().left, other.left);
    println!("{} {}", read(&shared), pinned_read(&other));

    let counted = Arc::pin(Countdown { left: 8 });
    println!(
        "{} {}",
        counted.as_ref().left,
        counted == Arc::pin(Countdown { left: 8 })
    );

    let mut boxed = Box::pin(Countdown { left: 2 });
    println!("{} {}", read(&boxed), written(&mut boxed, 1));
    println!("{} {:?}", pinned_written(&mut boxed), finished(boxed));
}
