//! What generated code throws: the runtime's panic.

use super::Runtime;
use crate::swift::{Thrown, Throws, Type};

/// What every function and closure of generated code throws: a panic.
pub(crate) fn panic_type() -> Type {
    Runtime::Panic.ty(Vec::new())
}

/// What a function or a closure that may panic throws.
pub(crate) fn panics() -> Throws {
    Throws {
        ty: panic_type(),
        thrown: Thrown::Panic,
    }
}
