//! Text the standard library makes of what is no text, in a crate that reads the address of text
//! (`str/placed-made.ts`): what `from_utf8`, `from_utf8_lossy` and `utf8_chunks` make of bytes lies
//! where they do, so they are a view of the array that keeps them, and what the `as_str` of `Chars`
//! and of `CharIndices` gives lies in the text the characters go over, which `chars` and
//! `char_indices` keep.

use oxc_ast::ast::Expression as JsExpression;
use rydshift_ir::expression::Expression;
use rydshift_ir::std_item::StdType;
use rydshift_ir::std_item::item::StdItem;
use rydshift_ir::std_item::iterator_type::StdIterator;
use rydshift_ir::std_item::library::LibraryFunction;
use rydshift_ir::std_item::string::StringFunction;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use super::super::super::TsCodegen;
use crate::decisions::IntegerHolding;

/// The library's functions that make text of bytes, with the member of the runtime's `Str` that
/// gives it where the bytes lie.
const MADE_OF_BYTES: &[(LibraryFunction, &str)] = &[
    (LibraryFunction::StrFromUtf8, "placedFromUtf8"),
    (
        LibraryFunction::StrFromUtf8Unchecked,
        "placedFromUtf8Unchecked",
    ),
    (LibraryFunction::StringFromUtf8Lossy, "placedFromUtf8Lossy"),
    (LibraryFunction::SliceUtf8Chunks, "placedUtf8Chunks"),
];

/// The library's functions that give text out of what holds where it lies, with the member that
/// gives it there.
const GIVEN_OF_HELD: &[(LibraryFunction, &str)] = &[
    (LibraryFunction::CharsAsStr, "placedCharsAsStr"),
    (LibraryFunction::CharIndicesAsStr, "placedCharIndicesAsStr"),
    (LibraryFunction::Utf8ChunkValid, "placedUtf8ChunkValid"),
];

/// The member `table` lists for `function`.
pub(super) fn listed<F: PartialEq + Copy>(
    table: &[(F, &'static str)],
    function: F,
) -> Option<&'static str> {
    table
        .iter()
        .find(|(listed, _)| *listed == function)
        .map(|(_, member)| *member)
}

/// Whether `ty` is a shared reference to text.
fn is_text(ty: &Type) -> bool {
    matches!(ty, Type::Reference { mutable: false, pointee } if **pointee == Type::Str)
}

/// Whether `output` is what the library's `function` makes of bytes: text, the text a result
/// holds, a `Cow` of text, or the chunks of the bytes.
fn makes_text(function: LibraryFunction, output: &Type) -> bool {
    if function == LibraryFunction::SliceUtf8Chunks {
        return matches!(
            output,
            Type::Std(StdType::Iterated(StdIterator::Utf8Chunks), _)
        );
    }
    if function == LibraryFunction::StringFromUtf8Lossy {
        return matches!(
            output,
            Type::Std(StdType::Cow, held) if held.first() == Some(&Type::Str)
        );
    }
    match output {
        Type::Std(StdType::Result, held) => held.first().is_some_and(is_text),
        output => is_text(output),
    }
}

impl<'a> TsCodegen<'_, 'a> {
    /// The member of the runtime's `Str` that gives, where it lies, the text the call of `item`
    /// makes of what is no text, or the characters of text that keep where it lies, in a crate
    /// that reads the address of text.
    pub(super) fn placed_made_text(
        &self,
        item: StdItem,
        arguments: &[&Expression],
        output: &Type,
    ) -> Option<&'static str> {
        if !self.places_pieces() {
            return None;
        }
        let of_text = arguments.first().is_some_and(|receiver| {
            matches!(
                receiver.ty.peel_references(),
                Type::Str | Type::Std(StdType::String, _)
            )
        });
        if item == StdItem::String(StringFunction::Chars) {
            return (of_text && matches!(output, Type::Std(StdType::Chars, _)))
                .then_some("placedChars");
        }
        if item == StdItem::String(StringFunction::CharIndices) {
            let member = if self.program.integers == IntegerHolding::Bigint {
                "placedCharIndicesWide"
            } else {
                "placedCharIndices"
            };
            return (of_text && matches!(output, Type::Std(StdType::CharIndices, _)))
                .then_some(member);
        }
        let StdItem::Library(function) = item else {
            return None;
        };
        if let Some(member) = listed(GIVEN_OF_HELD, function) {
            return is_text(output).then_some(member);
        }
        listed(MADE_OF_BYTES, function).filter(|_| makes_text(function, output))
    }

    /// What the placed call of the library's `function` at `span` is handed after the bytes it
    /// makes text of: where an array borrowed whole lies. The bytes of a shared slice are a view of
    /// the array that keeps them where the crate reads the address of one, made so by generating
    /// it again; any other may be a copy.
    pub(crate) fn made_text_operands(
        &self,
        function: LibraryFunction,
        arguments: &[&Expression],
        span: SpanId,
    ) -> Vec<JsExpression<'a>> {
        match arguments.first() {
            Some(bytes) if listed(MADE_OF_BYTES, function).is_some() => {
                self.bytes_lying(bytes, span)
            }
            Some(_) | None => Vec::new(),
        }
    }

    /// Where `bytes`, handed at `span` to a call that keeps where they lie, lie: an array borrowed
    /// whole is handed its place. A shared slice is made a view of the array that keeps it by
    /// generating the crate again where it is not yet one.
    pub(super) fn bytes_lying(&self, bytes: &Expression, span: SpanId) -> Vec<JsExpression<'a>> {
        if let Type::Reference {
            mutable: false,
            pointee,
        } = &bytes.ty
            && matches!(pointee.as_ref(), Type::Slice(_))
        {
            self.address_read(pointee);
            if !self.addressed.own().holds(pointee) {
                self.unplaced(pointee, span);
            }
        }
        self.array_lying(bytes).into_iter().collect()
    }
}
