//! Text the standard library makes of bytes, in a crate that reads where text lies: it lies where
//! they do (`str/PlacedBytesText.swift`), so the bytes are handed as the `MutSlice` that says where
//! they lie, made so by generating the crate again with slices of bytes addressed. Text owned at
//! once or only formatted, and any in a crate that reads where no text lies, is made as any other
//! call makes it, and nothing reads where the bytes it is made of lie.

use rydshift_ir::expression::Expression;
use rydshift_ir::places::Keeping;
use rydshift_ir::std_item::library::LibraryFunction;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::{IntType, Ty, Type};

use super::called::Panics;
use crate::body::Lowering;
use crate::runtime::Runtime;
use crate::swift::{Expression as SwiftExpression, Statement};

/// The library's functions that make text of bytes, with the runtime's member of `Str` that makes
/// it where the bytes lie, and whether it may panic.
const MADE_OF_BYTES: &[(LibraryFunction, &str, Panics)] = &[
    (
        LibraryFunction::StrFromUtf8,
        "placedFromUtf8",
        Panics::Never,
    ),
    (
        LibraryFunction::StrFromUtf8Unchecked,
        "placedFromUtf8Unchecked",
        Panics::Never,
    ),
    (
        LibraryFunction::StringFromUtf8Lossy,
        "placedFromUtf8Lossy",
        Panics::May,
    ),
    (
        LibraryFunction::SliceUtf8Chunks,
        "placedUtf8Chunks",
        Panics::Never,
    ),
];

impl<'ir> Lowering<'ir, '_> {
    /// Whether the call of the library's `function` at `span` makes text of bytes where nothing
    /// reads where the text lies, so that nothing reads where the bytes do.
    pub(super) fn unplaced_bytes_text(&self, function: LibraryFunction, span: SpanId) -> bool {
        MADE_OF_BYTES
            .iter()
            .any(|(listed, _, _)| *listed == function)
            && (!self.module.context.addressed.own().holds(&Type::Str)
                || self.shown.contains(&span))
    }

    /// The call of the library's `function` that makes text of the bytes `arguments` begin with,
    /// where it lies, in a crate that reads where text lies; `None` where it is made as any other
    /// call is, and `Some(None)` once it is refused.
    pub(super) fn placed_bytes_text(
        &mut self,
        function: LibraryFunction,
        arguments: &'ir [Expression],
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<Option<SwiftExpression>> {
        let (member, panics) = MADE_OF_BYTES
            .iter()
            .find(|(listed, _, _)| *listed == function)
            .map(|(_, member, panics)| (*member, *panics))?;
        // The text lies where the bytes do, which is read only where the address of text is, and
        // not of text owned at once or only formatted.
        if !self.module.context.addressed.own().holds(&Type::Str) || self.shown.contains(&span) {
            return None;
        }
        let bytes = Type::Slice(Ty::new(Type::Int(IntType::U8)));
        let handed = arguments.first()?;
        if !matches!(&handed.ty, Type::Reference { mutable: false, pointee } if **pointee == bytes)
        {
            return None;
        }
        // Where the bytes lie is read through the text; their slices say so once generated again.
        if !self.module.addressed_slice(&bytes) {
            self.module.context.addresses.borrow_mut().read(&bytes);
            self.unplaced(&bytes, span);
            return None;
        }
        let Some(slice) = self.addressed(handed, Keeping::Elsewhere, out) else {
            return Some(None);
        };
        let made = Runtime::Str.value().member(member).call(vec![slice]);
        Some(Some(match panics {
            Panics::May => made.tried(),
            Panics::Never => made,
        }))
    }
}
