//! Where a `LazyCell` and a `LazyLock` call the closure they were made with, after the call that
//! takes it returns: forced by a shared borrow, and by a mutable one, each from a line of its own.
use std::cell::LazyCell;
use std::io;
use std::sync::LazyLock;

use super::super::record_caught;

/// Panics at the location the closure that calls it is handed.
#[expect(
    clippy::panic,
    reason = "the oracle records where a tracked panic is reported, which this raises"
)]
#[track_caller]
fn fail<Value>() -> Value {
    panic!("location oracle probe")
}

pub(super) fn record_sites() -> io::Result<()> {
    record_caught("lazyCellForceCalled", || {
        let lazy = LazyCell::new(
            #[track_caller]
            || fail::<u8>(),
        );
        let _value = *lazy;
    })?;
    record_caught("lazyCellForceMutCalled", || {
        let mut lazy = LazyCell::new(
            #[track_caller]
            || fail::<u8>(),
        );
        let _value = &mut *lazy;
    })?;
    record_caught("lazyLockForceCalled", || {
        let lazy = LazyLock::new(
            #[track_caller]
            || fail::<u8>(),
        );
        let _value = *lazy;
    })?;
    record_caught("lazyLockForceMutCalled", || {
        let mut lazy = LazyLock::new(
            #[track_caller]
            || fail::<u8>(),
        );
        let _value = &mut *lazy;
    })?;
    Ok(())
}
