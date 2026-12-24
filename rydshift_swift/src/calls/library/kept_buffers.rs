//! Owned conversions of text that hand a buffer on, in a crate that reads where text or a byte
//! lies (`string/KeptBuffers.swift`): a string made of a vector's buffer, a vector of a string's,
//! and the box a string hands its buffer to, lie where that buffer did, as Rust's reuse it.

use rydshift_ir::expression::Expression;
use rydshift_ir::std_item::library::LibraryFunction;
use rydshift_ir::symbol::SpanId;

use super::called::{Called, Panics};
use crate::body::Lowering;
use crate::runtime::Runtime;
use crate::swift::{Expression as SwiftExpression, Statement};

// `FromUtf8Error::into_bytes` gives back the vector the error holds, so it keeps where it lies.

/// The library's functions that hand a buffer on, with the member of the runtime's `RustString`
/// that keeps where it lies.
const KEPT: &[(LibraryFunction, &str)] = &[
    (LibraryFunction::StringIntoBytes, "placedIntoBytes"),
    (LibraryFunction::StringFromUtf8, "placedFromUtf8"),
    (
        LibraryFunction::StringFromUtf8Unchecked,
        "placedFromUtf8Unchecked",
    ),
    (LibraryFunction::StringIntoBoxedStr, "placedIntoBoxedStr"),
    (LibraryFunction::StrIntoString, "placedIntoString"),
];

impl<'ir> Lowering<'ir, '_> {
    /// The call of the library's `function` that keeps where the buffer it hands on lies, in a
    /// crate that reads where text or a byte lies; `None` where it is made as any other call is,
    /// and `Some(None)` once it is refused.
    pub(super) fn kept_buffer_call(
        &mut self,
        function: LibraryFunction,
        arguments: &'ir [Expression],
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<Option<SwiftExpression>> {
        let member = KEPT
            .iter()
            .find(|(listed, _)| *listed == function)
            .map(|(_, member)| *member)?;
        if !self.module.places_viewed_text() {
            return None;
        }
        Some(self.runtime_call(
            Called::Made(Runtime::RustString, member),
            Panics::Never,
            arguments,
            span,
            out,
        ))
    }
}
