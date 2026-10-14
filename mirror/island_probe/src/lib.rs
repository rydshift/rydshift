//! A crate with islands, written by hand: the exports the compiler generates for an island
//! function, over the support source it injects. The runtime that hosts an island is tested
//! against this, built for the island target.

/// The support source as a module of this crate, which is how a crate with islands has it.
#[path = "../../island/src/support.rs"]
mod support;

use std::cell::Cell;
use std::hint::black_box;
use std::io::Write;

thread_local! {
    static DROPPED: Cell<u32> = const { Cell::new(0) };
}

/// Counts and announces its own drop, so a host can tell that a panic unwound through the
/// frame that held it.
struct Guard;

impl Drop for Guard {
    fn drop(&mut self) {
        DROPPED.with(|dropped| dropped.set(dropped.get() + 1));
        println!("guard dropped");
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn probe_add(left: i32, right: i32) -> i32 {
    support::guarded(|| left + right)
}

/// Divides with a guard alive: a zero divisor panics, and the guard must still be dropped.
#[unsafe(no_mangle)]
pub extern "C" fn probe_divide(dividend: i32, divisor: i32) -> i32 {
    support::guarded(|| {
        let _guard = Guard;
        println!("dividing");
        dividend / divisor
    })
}

/// How many guards have been dropped so far.
#[unsafe(no_mangle)]
pub extern "C" fn probe_dropped() -> u32 {
    support::guarded(|| DROPPED.with(Cell::get))
}

/// Always panics, with a message that is not ASCII and names its argument.
#[unsafe(no_mangle)]
pub extern "C" fn probe_refuse(width: u32) -> u32 {
    support::guarded(|| {
        assert!(
            black_box(false),
            "la largeur {width} est refus\u{e9}e \u{2192} non"
        );
        width
    })
}

/// Writes to both streams without ending either line.
#[unsafe(no_mangle)]
pub extern "C" fn probe_say(value: i32) {
    support::guarded(|| {
        print!("out {value}");
        eprint!("err {value}");
    });
}

/// A 64-bit value through the boundary and back.
#[unsafe(no_mangle)]
pub extern "C" fn probe_negate_wide(value: i64) -> i64 {
    support::guarded(|| value.wrapping_neg())
}

#[unsafe(no_mangle)]
pub extern "C" fn probe_halve(value: f64) -> f64 {
    support::guarded(|| value / 2.0)
}

/// Leaves a byte that is not UTF-8 waiting on standard output, for the flush that follows the
/// call. Returns 1 when writing it already failed.
#[unsafe(no_mangle)]
pub extern "C" fn probe_write_invalid() -> i32 {
    support::guarded(|| i32::from(std::io::stdout().write_all(&[0xFF]).is_err()))
}

/// Writes one two-byte character in two writes, flushed apart, then ends the line. Returns
/// how many of the three steps failed.
#[unsafe(no_mangle)]
pub extern "C" fn probe_split_character() -> i32 {
    support::guarded(|| {
        let mut output = std::io::stdout();
        let steps = [
            output.write_all(&[0xC3]),
            output.flush(),
            output.write_all(&[0xA9, b'\n']),
        ];
        let failed = steps.iter().filter(|step| step.is_err()).count();
        i32::try_from(failed).unwrap_or(i32::MAX)
    })
}
