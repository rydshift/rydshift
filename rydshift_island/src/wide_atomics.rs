//! Atomics of 128 bits, which an island compiled for WebAssembly declares and LLVM makes calls
//! of. Each operation reads and writes the 16 bytes behind one lock, which makes it as
//! indivisible as Rust says an atomic operation is, and as strongly ordered as any ordering it
//! is handed asks. Every crate of an island writes them, weakly, and the island links one.

use crate::__rydshift_extern_std::sync::atomic::{AtomicBool, Ordering};

/// Whether a thread is in an operation.
static HELD: AtomicBool = AtomicBool::new(false);

/// `operate`, with no other operation running.
fn locked<R>(operate: impl FnOnce() -> R) -> R {
    while HELD
        .compare_exchange_weak(false, true, Ordering::Acquire, Ordering::Relaxed)
        .is_err()
    {
        std::hint::spin_loop();
    }
    let made = operate();
    HELD.store(false, Ordering::Release);
    made
}

/// `change` of what `place` holds and `value`, written there, giving what it held.
///
/// # Safety
///
/// `place` is the aligned address of a `u128` no other code reads or writes but these.
unsafe fn updated(place: *mut u128, value: u128, change: impl Fn(u128, u128) -> u128) -> u128 {
    locked(|| {
        // SAFETY: the caller hands the address of an atomic of 128 bits, which only these
        // functions reach, and the lock keeps every other one out.
        let held = unsafe { place.read() };
        // SAFETY: as above.
        unsafe { place.write(change(held, value)) };
        held
    })
}

/// # Safety
///
/// `place` is the aligned address of a `u128` no other code reads or writes but these.
#[linkage = "weak"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __atomic_load_16(place: *const u128, _order: i32) -> u128 {
    // SAFETY: the caller hands the address of an atomic of 128 bits, which only these
    // functions reach, and the lock keeps every other one out.
    locked(|| unsafe { place.read() })
}

/// # Safety
///
/// `place` is the aligned address of a `u128` no other code reads or writes but these.
#[linkage = "weak"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __atomic_store_16(place: *mut u128, value: u128, _order: i32) {
    // SAFETY: as in `__atomic_load_16`.
    locked(|| unsafe { place.write(value) });
}

/// # Safety
///
/// `place` is the aligned address of a `u128` no other code reads or writes but these.
#[linkage = "weak"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __atomic_exchange_16(place: *mut u128, value: u128, _order: i32) -> u128 {
    // SAFETY: the caller's.
    unsafe { updated(place, value, |_, given| given) }
}

/// Writes `desired` where `place` holds what `expected` does; otherwise writes what it holds
/// to `expected`. Whether it wrote.
///
/// # Safety
///
/// `place` is the aligned address of a `u128` no other code reads or writes but these, and
/// `expected` that of one its caller holds.
#[linkage = "weak"]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __atomic_compare_exchange_16(
    place: *mut u128,
    expected: *mut u128,
    desired: u128,
    _success: i32,
    _failure: i32,
) -> bool {
    locked(|| {
        // SAFETY: as in `__atomic_load_16`; `expected` is the caller's own.
        let (held, wanted) = unsafe { (place.read(), expected.read()) };
        if held == wanted {
            // SAFETY: as above.
            unsafe { place.write(desired) };
            true
        } else {
            // SAFETY: as above.
            unsafe { expected.write(held) };
            false
        }
    })
}

/// The `fetch_` operations: each writes what it makes of the value held and the one given,
/// and gives what was held.
macro_rules! fetched {
    ($($name:ident => $change:expr),* $(,)?) => {$(
        /// # Safety
        ///
        /// `place` is the aligned address of a `u128` no other code reads or writes but
        /// these.
        #[linkage = "weak"]
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name(place: *mut u128, value: u128, _order: i32) -> u128 {
            // SAFETY: the caller's.
            unsafe { updated(place, value, $change) }
        }
    )*};
}

fetched! {
    __atomic_fetch_add_16 => u128::wrapping_add,
    __atomic_fetch_sub_16 => u128::wrapping_sub,
    __atomic_fetch_and_16 => |held, given| held & given,
    __atomic_fetch_or_16 => |held, given| held | given,
    __atomic_fetch_xor_16 => |held, given| held ^ given,
    __atomic_fetch_nand_16 => |held, given| !(held & given),
}
