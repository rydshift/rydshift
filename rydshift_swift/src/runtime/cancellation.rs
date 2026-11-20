//! What generated code that steps a future's body throws.

use super::thrown::panic_type;
use crate::swift::{Thrown, Throws};

/// What a function or a closure that reads a resumption throws: the cancellation of the future
/// whose body it steps, as well as a panic.
pub(crate) fn cancels() -> Throws {
    Throws {
        ty: panic_type(),
        thrown: Thrown::Cancellation,
    }
}
