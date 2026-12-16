//! Generic code a dependent crate hands a closure that tracks its caller.

use std::panic::Location;

/// Hands `call` to the standard library.
#[expect(
    clippy::unnecessary_map_on_constructor,
    reason = "`map` is what calls the callable"
)]
pub fn mapped<Call: FnOnce(u8) -> u32>(call: Call) -> Option<u32> {
    Some(1).map(call)
}

/// Calls `call` itself.
pub fn called<Call: Fn(u8) -> u32>(call: Call) -> u32 {
    call(2)
}

/// Hands `call` to a standard function that reports where it is called.
#[track_caller]
#[expect(
    clippy::unnecessary_literal_unwrap,
    reason = "`unwrap_or_else` is what calls the closure"
)]
pub fn defaulted<Call: FnOnce() -> u32>(call: Call) -> u32 {
    println!("defaulted at {}", Location::caller());
    None.unwrap_or_else(call)
}

/// Hands `call` to the standard library, which calls it from the iterator it makes, after the
/// call that takes it returns.
pub fn counted<Call: FnMut() -> Option<u8>>(call: Call) -> usize {
    std::iter::from_fn(call).count()
}

/// Calls the borrow it is handed as often as it likes, and lends it on.
pub fn borrowed<Call: Fn(u8) -> u32>(call: Call) -> u32 {
    Some(3).map(&call).unwrap_or_default() + Some(4).map(&call).unwrap_or_default()
}

/// Holds a callable, which it hands the standard library from a method of its own.
pub struct Runner<Call> {
    pub call: Call,
    pub runs: u32,
}

impl<Call: FnMut(u8) -> u32> Runner<Call> {
    pub fn new(call: Call) -> Self {
        Self { call, runs: 0 }
    }

    /// Lends the callable to the standard library.
    pub fn run(&mut self, value: u8) -> Option<u32> {
        self.runs += 1;
        Some(value).map(&mut self.call)
    }

    /// Calls the callable itself, and then hands it on for good.
    pub fn finish(mut self) -> Vec<u32> {
        let first = (self.call)(7);
        std::iter::once(first)
            .chain([8, 9].into_iter().map(self.call))
            .collect()
    }
}

/// Calls `call` from one place, hands it to the standard library from two, and calls it again.
#[expect(
    clippy::unnecessary_map_on_constructor,
    reason = "`Option::map` is one of the two places of the standard library `call` is handed to"
)]
pub fn several<Call: Fn(u8) -> u32 + Copy>(call: Call) -> Vec<u32> {
    let mut answers = vec![call(1)];
    answers.extend(Some(2).map(call));
    answers.extend([3, 4].into_iter().map(call));
    answers.push(call(5));
    answers
}

/// Keeps those `call` says to, which each method of the iterator asks from a line of its own.
pub fn kept<Call: FnMut(&u8) -> bool>(values: Vec<u8>, call: Call) -> (Option<u8>, Vec<u8>) {
    let mut kept = values.into_iter().filter(call);
    (kept.next(), kept.collect())
}

/// A callable kept as a trait object, which is called where the object calls it.
pub fn kept_boxed(call: Box<dyn Fn(u8) -> u32 + '_>) -> u32 {
    call(6) + Some(7).map(&call).unwrap_or_default()
}
