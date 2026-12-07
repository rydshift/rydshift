//! A box of an iterator of the crate's is an iterator, as Rust's `impl Iterator for Box<I>`
//! makes it: it forwards `next`, `size_hint`, `nth`, `next_back` and `len` to what it holds, and
//! takes Rust's defaults over its own `next` for the rest, so an override of `fold` that it holds
//! is not called. Generic code that folds the iterator itself through a bound calls its own.

struct Countdown(u32);

impl Iterator for Countdown {
    type Item = u32;
    fn next(&mut self) -> Option<u32> {
        println!("next {}", self.0);
        if self.0 == 0 {
            return None;
        }
        self.0 -= 1;
        Some(self.0)
    }
    fn size_hint(&self) -> (usize, Option<usize>) {
        let left = usize::try_from(self.0).unwrap_or(usize::MAX);
        (left, Some(left))
    }
    fn nth(&mut self, n: usize) -> Option<u32> {
        println!("nth {n}");
        for _ in 0..n {
            self.next()?;
        }
        self.next()
    }
    fn fold<B, F: FnMut(B, u32) -> B>(self, init: B, mut f: F) -> B {
        println!("own fold");
        let mut accumulated = init;
        for value in (0..self.0).rev() {
            accumulated = f(accumulated, value);
        }
        accumulated
    }
}

impl DoubleEndedIterator for Countdown {
    fn next_back(&mut self) -> Option<u32> {
        println!("next_back {}", self.0);
        if self.0 == 0 {
            return None;
        }
        self.0 -= 1;
        Some(0)
    }
}

/// Folds through a bound, which reaches an iterator's own `fold` with the closure as the standard
/// library's default would take it.
fn saturated<I: Iterator<Item = u32>>(items: I) -> u32 {
    items.fold(0, |sum, value| {
        sum.saturating_mul(1000).saturating_add(value)
    })
}

#[expect(
    clippy::while_let_on_iterator,
    reason = "the fixture holds `next` of a box of an iterator"
)]
#[expect(
    clippy::unnecessary_fold,
    reason = "the fixture holds the default `fold` a box takes over its own `next`"
)]
#[expect(
    clippy::double_ended_iterator_last,
    reason = "the fixture holds `last` dispatching through the iterator's `fold` override"
)]
pub fn main() {
    let mut boxed = Box::new(Countdown(5));
    println!("{:?}", boxed.next());
    println!("{:?}", boxed.nth(1));
    println!("{:?}", boxed.size_hint());
    println!("{:?}", boxed.next_back());
    let total = boxed.fold(0, |sum, value| sum + value);
    println!("{total}");
    let mut held = Box::new(Countdown(3));
    while let Some(value) = held.next() {
        println!("got {value}");
    }
    let summed: u32 = Box::new(Countdown(3)).sum();
    println!("{summed}");
    println!("last {:?}", Countdown(3).last());
    for value in Box::new(Countdown(2)) {
        println!("loop {value}");
    }
    println!("{}", saturated(Countdown(5)));
}
