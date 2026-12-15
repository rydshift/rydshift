//! Covers: fixtures::pinned_slots.
//! `Pin::set`, which drops what the place held as it writes the next; `Pin::as_deref_mut`, the
//! pin of what a pinned pointer points to; and a `#[track_caller]` `deref` and `deref_mut`
//! called through a pin, which report where the standard library's `Pin` calls them.

use std::future::Future;
use std::ops::{Deref, DerefMut};
use std::panic::Location;
use std::pin::{Pin, pin};
use std::task::{Context, Poll, Waker};

struct Noisy(u8);

impl Drop for Noisy {
    fn drop(&mut self) {
        println!("drop {}", self.0);
    }
}

struct Steps {
    left: u8,
    sum: u32,
}

impl Future for Steps {
    type Output = u32;

    fn poll(mut self: Pin<&mut Self>, _context: &mut Context<'_>) -> Poll<u32> {
        if self.left == 0 {
            return Poll::Ready(self.sum);
        }
        let left = self.left - 1;
        let sum = self.sum + u32::from(self.left);
        self.set(Steps { left, sum });
        Poll::Pending
    }
}

struct Pointing {
    value: u32,
}

/// The line of the standard library a tracked method was called from, and whether it is one.
fn told(name: &str, location: &Location<'_>) {
    let file = location.file();
    let kept = file.rsplit('/').next().unwrap_or(file);
    println!(
        "{name} {kept} {} {}",
        location.line() > 0,
        file.contains("pin")
    );
}

impl Deref for Pointing {
    type Target = u32;

    #[track_caller]
    fn deref(&self) -> &u32 {
        told("deref", Location::caller());
        &self.value
    }
}

impl DerefMut for Pointing {
    #[track_caller]
    fn deref_mut(&mut self) -> &mut u32 {
        told("deref_mut", Location::caller());
        &mut self.value
    }
}

fn generic<Pointer: DerefMut<Target: Sized>>(mut pinned: Pin<Pointer>, next: Pointer::Target) {
    pinned.set(next);
}

fn bumped(pointer: Pin<&mut Pin<Box<Steps>>>, context: &mut Context<'_>) -> Poll<u32> {
    pointer.as_deref_mut().poll(context)
}

pub fn main() {
    let mut place = pin!(Noisy(1));
    place.set(Noisy(2));
    println!("set {}", place.0);
    place.set(Noisy(3));

    let mut boxed = Box::pin(Noisy(4));
    boxed.set(Noisy(5));
    boxed.as_mut().set(Noisy(6));
    println!("boxed {}", boxed.0);
    generic(boxed, Noisy(7));

    let mut count = 5_u32;
    let mut pinned = Pin::new(&mut count);
    pinned.set(9);
    *pinned += 1;
    println!("{count}");

    let mut context = Context::from_waker(Waker::noop());
    let mut steps = Box::pin(Steps { left: 2, sum: 0 });
    let mut pin = Pin::new(&mut steps);
    for _ in 0..3 {
        println!("{:?}", bumped(pin.as_mut(), &mut context));
    }

    let mut pointing = Pin::new(Pointing { value: 3 });
    println!("{}", *pointing);
    println!("{}", pointing.as_ref());
    *pointing.as_mut() = 4;
    pointing.set(5);
    println!("{}", Pin::into_inner(pointing).value);
    println!("end");
}
