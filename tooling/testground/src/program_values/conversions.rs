//! A type of the program's that implements the function traits handed to generic code that makes
//! or converts one through another bound: parsed from text, made by its `Default` where its type
//! names the caller's own parameter, combined with another of its type by a trait of the crate's
//! whose parameter is `Self`, polled as a future, owned through `Clone`, borrowed and converted
//! into itself, viewed, reached and indexed as itself, indexed by another of its type, given and
//! taken in an option by a trait of the crate's, summed and gathered from values of its type, and
//! stepping to others of its type.

use std::borrow::Borrow;
use std::future::Future;
use std::iter::Sum;
use std::ops::{Deref, Index};
use std::pin::Pin;
use std::str::FromStr;
use std::task::{Context, Poll, Waker};

use super::Adder;
use super::bounded::Scaled;
use super::described::Counter;

impl FromStr for Adder {
    type Err = String;

    fn from_str(text: &str) -> Result<Adder, String> {
        text.parse::<u32>()
            .map(|step| Adder { step, calls: 0 })
            .map_err(|error| format!("{error}"))
    }
}

fn parsed<F: Fn(u32) -> u32 + FromStr>(text: &str) -> Option<u32> {
    text.parse::<F>().ok().map(|function| function(1))
}

fn made_scaled<F: Fn(u32) -> u32 + Default>() -> u32 {
    F::default()(3)
}

fn made_in<T: Copy + Into<u32> + Default>() -> u32 {
    made_scaled::<Scaled<T>>()
}

/// What makes one of two values of its type.
pub trait Combined<Other = Self> {
    fn combined(&self, other: &Other) -> Self;
}

impl Combined for Adder {
    fn combined(&self, other: &Adder) -> Adder {
        Adder {
            step: self.step.saturating_add(other.step),
            calls: 0,
        }
    }
}

fn joined<F: Fn(u32) -> u32 + Combined>(first: F, second: F) -> u32 {
    first.combined(&second)(1)
}

impl Future for Counter {
    type Output = u32;

    fn poll(self: Pin<&mut Self>, _context: &mut Context<'_>) -> Poll<u32> {
        Poll::Ready(self.count)
    }
}

fn polled_once<F: FnMut() -> u32 + Future<Output = u32> + Unpin>(
    mut function: F,
) -> (u32, Poll<u32>) {
    let called = function();
    let polled = Pin::new(&mut function).poll(&mut Context::from_waker(Waker::noop()));
    (called, polled)
}

fn owned<F: Fn(u32) -> u32 + ToOwned<Owned = F>>(function: &F) -> u32 {
    function.to_owned()(1)
}

#[expect(
    clippy::useless_conversion,
    reason = "the fixture converts a value into its own type through `Into`, as generic code does"
)]
fn borrowed_and_converted<F: Fn(u32) -> u32 + Borrow<F> + Into<F>>(function: F) -> u32 {
    let lent: &F = function.borrow();
    let first = lent(1);
    let converted: F = function.into();
    first.saturating_add(converted(2))
}

impl Sum for Adder {
    fn sum<I: Iterator<Item = Adder>>(items: I) -> Adder {
        items.fold(Adder { step: 0, calls: 0 }, |total, item| Adder {
            step: total.step.saturating_add(item.step),
            calls: 0,
        })
    }
}

impl FromIterator<Adder> for Adder {
    fn from_iter<I: IntoIterator<Item = Adder>>(items: I) -> Adder {
        items.into_iter().sum()
    }
}

fn summed<F: Fn(u32) -> u32 + Sum>(items: Vec<F>) -> u32 {
    items.into_iter().sum::<F>()(1)
}

fn gathered<F: Fn(u32) -> u32 + FromIterator<F>>(items: Vec<F>) -> u32 {
    items.into_iter().collect::<F>()(1)
}

impl AsRef<Adder> for Adder {
    fn as_ref(&self) -> &Adder {
        self
    }
}

impl AsMut<Adder> for Adder {
    fn as_mut(&mut self) -> &mut Adder {
        self
    }
}

impl Index<usize> for Adder {
    type Output = Adder;

    fn index(&self, _position: usize) -> &Adder {
        self
    }
}

fn viewed<F: Fn(u32) -> u32 + AsRef<F> + AsMut<F> + Index<usize, Output = F>>(
    mut function: F,
) -> u32 {
    let first = function.as_ref()(1);
    let second = (function.as_mut())(2);
    first.saturating_add(second).saturating_add(function[0](3))
}

/// What adds one, reaches itself, and is indexed by another of its type.
#[derive(Debug, Clone, Copy)]
pub struct Echo {
    pub step: u32,
}

impl FnOnce<(u32,)> for Echo {
    type Output = u32;

    extern "rust-call" fn call_once(self, arguments: (u32,)) -> u32 {
        Fn::call(&self, arguments)
    }
}

impl FnMut<(u32,)> for Echo {
    extern "rust-call" fn call_mut(&mut self, arguments: (u32,)) -> u32 {
        Fn::call(&*self, arguments)
    }
}

impl Fn<(u32,)> for Echo {
    extern "rust-call" fn call(&self, arguments: (u32,)) -> u32 {
        arguments.0.saturating_add(self.step)
    }
}

impl Deref for Echo {
    type Target = Echo;

    fn deref(&self) -> &Echo {
        self
    }
}

impl Index<Echo> for Echo {
    type Output = u32;

    fn index(&self, other: Echo) -> &u32 {
        if other.step > self.step {
            &u32::MAX
        } else {
            &self.step
        }
    }
}

fn dereferenced<F: Fn(u32) -> u32 + Deref<Target = F>>(function: &F) -> u32 {
    (**function)(1)
}

fn indexed<F: Index<F, Output = u32> + Copy>(function: F) -> u32 {
    function[function]
}

fn reached<F: Fn(u32) -> u32 + Deref<Target = F> + Index<F, Output = u32> + Copy>(
    function: F,
) -> (u32, u32) {
    (dereferenced(&function), indexed(function))
}

/// What may give another of its type, and takes one it may not have.
pub trait Maybe: Sized {
    fn maybe(&self, keep: bool) -> Option<Self>;
    fn or(self, other: Option<Self>) -> Self;
}

impl Maybe for Adder {
    fn maybe(&self, keep: bool) -> Option<Adder> {
        keep.then(|| Adder {
            step: self.step.saturating_add(1),
            calls: 0,
        })
    }

    fn or(self, other: Option<Adder>) -> Adder {
        other.unwrap_or(self)
    }
}

fn maybe_applied<F: Fn(u32) -> u32 + Maybe>(function: F) -> (Option<u32>, u32) {
    let kept = function.maybe(true).map(|made| made(1));
    let other = function.maybe(false);
    (kept, function.or(other)(2))
}

/// What adds its step, and steps to one of twice its step.
#[derive(Debug)]
pub struct Doubling {
    pub step: u32,
}

impl FnOnce<(u32,)> for Doubling {
    type Output = u32;

    extern "rust-call" fn call_once(self, arguments: (u32,)) -> u32 {
        self.call(arguments)
    }
}

impl FnMut<(u32,)> for Doubling {
    extern "rust-call" fn call_mut(&mut self, arguments: (u32,)) -> u32 {
        self.call(arguments)
    }
}

impl Fn<(u32,)> for Doubling {
    extern "rust-call" fn call(&self, arguments: (u32,)) -> u32 {
        arguments.0.saturating_add(self.step)
    }
}

impl Iterator for Doubling {
    type Item = Doubling;

    fn next(&mut self) -> Option<Doubling> {
        (self.step < 20).then(|| {
            self.step = self.step.saturating_mul(2);
            Doubling { step: self.step }
        })
    }
}

#[expect(
    clippy::while_let_on_iterator,
    reason = "the fixture steps the value by `next` through its bound, as generic code does"
)]
fn stepped<F: Fn(u32) -> u32 + Iterator<Item = F>>(mut function: F) -> Vec<u32> {
    let mut seen = vec![function(1)];
    while let Some(next) = function.next() {
        seen.push(next(1));
    }
    seen
}

pub fn made_and_converted() {
    println!("{:?} {:?}", parsed::<Adder>("4"), parsed::<Adder>("four"));
    println!("{}", made_in::<u8>());
    println!(
        "{}",
        joined(Adder { step: 2, calls: 0 }, Adder { step: 30, calls: 0 })
    );
    println!("{:?}", polled_once(Counter::default()));
    println!("{}", owned(&Adder { step: 6, calls: 0 }));
    println!("{}", borrowed_and_converted(Adder { step: 10, calls: 0 }));
    let adders = || vec![Adder { step: 1, calls: 0 }, Adder { step: 20, calls: 0 }];
    println!("{} {}", summed(adders()), gathered(adders()));
    println!("{:?}", stepped(Doubling { step: 3 }));
    println!(
        "{}",
        viewed(Adder {
            step: 100,
            calls: 0
        })
    );
    println!("{:?}", reached(Echo { step: 4 }));
    println!("{:?}", maybe_applied(Adder { step: 7, calls: 0 }));
}
