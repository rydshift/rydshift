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

/// Calls the borrow it is handed as often as it likes, and lends it on.
pub fn borrowed<Call: Fn(u8) -> u32>(call: Call) -> u32 {
    Some(3).map(&call).unwrap_or_default() + Some(4).map(&call).unwrap_or_default()
}
