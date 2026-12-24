//! Operating-system text, paths and C strings in a crate that reads the address of text
//! (`path/placed-os-str.ts`, `path/placed-paths.ts`, `ffi/placed-c-str.ts`): each view a call makes
//! of other bytes is laid where those lie, so the text `to_str` and `to_string_lossy` give of it lies
//! there too. A crate that reads no address of text keeps the plain forms, which copy.

use oxc_ast::ast::Expression as JsExpression;
use rydshift_ir::expression::Expression;
use rydshift_ir::std_item::StdType;
use rydshift_ir::std_item::c_str::CStrFunction;
use rydshift_ir::std_item::item::StdItem;
use rydshift_ir::std_item::num::NumFunction;
use rydshift_ir::std_item::path::{PathFunction, PathType};
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use super::super::super::TsCodegen;
use super::placed_made::listed;

/// The path functions that give a view of bytes or text of a view, with the placed member, in the
/// namespace the plain form's is in.
const PLACED_PATHS: &[(PathFunction, &str)] = &[
    (PathFunction::OsStrFromBytes, "placedFromBytes"),
    (PathFunction::OsStrFromEncodedBytes, "placedFromBytes"),
    (PathFunction::OsStrToStr, "placedToStr"),
    (PathFunction::PathToStr, "placedToStr"),
    (PathFunction::OsStrSplitAt, "placedSplitAt"),
    (PathFunction::OsStrSplitAtChecked, "placedSplitAtChecked"),
    (
        PathFunction::OsStrSliceEncodedBytes,
        "placedSliceEncodedBytes",
    ),
    (PathFunction::PathParent, "placedParent"),
    (PathFunction::PathAncestors, "placedAncestors"),
    (PathFunction::PathFileName, "placedFileName"),
    (PathFunction::PathFileStem, "placedFileStem"),
    (PathFunction::PathFilePrefix, "placedFilePrefix"),
    (PathFunction::PathExtension, "placedExtension"),
    (PathFunction::PathStripPrefix, "placedStripPrefix"),
    (PathFunction::PathTrimPrefix, "placedTrimPrefix"),
    (PathFunction::PathTrimTrailingSep, "placedTrimTrailingSep"),
    (PathFunction::PathComponents, "placedComponents"),
    (PathFunction::PathIter, "placedIter"),
    (PathFunction::ComponentAsOsStr, "placedAsOsStr"),
];

/// The C string functions that give a view of bytes or text of one, with the placed member.
const PLACED_C_STRS: &[(CStrFunction, &str)] = &[
    (CStrFunction::CStrFromBytesWithNul, "placedFromBytesWithNul"),
    (
        CStrFunction::CStrFromBytesUntilNul,
        "placedFromBytesUntilNul",
    ),
    (CStrFunction::CStrToBytes, "placedToBytes"),
    (CStrFunction::CStringAsBytes, "placedToBytes"),
    (CStrFunction::CStrToStr, "placedToStr"),
];

impl<'a> TsCodegen<'_, 'a> {
    /// The placed `to_string_lossy`, which makes an owned string as the program holds strings.
    fn placed_lossy(&self) -> &'static str {
        if self.holds_string_objects() {
            "placedToStringLossyHeld"
        } else {
            "placedToStringLossy"
        }
    }

    /// The member that gives what `function` views, or the text of a view, where its bytes lie, in
    /// a crate that reads the address of text.
    pub(crate) fn placed_path_member(&self, function: PathFunction) -> Option<&'static str> {
        if let Some(kept) = self.kept_path_member(function) {
            return Some(kept);
        }
        if !self.places_pieces() {
            return None;
        }
        if matches!(
            function,
            PathFunction::OsStrToStringLossy | PathFunction::PathToStringLossy
        ) {
            return Some(self.placed_lossy());
        }
        listed(PLACED_PATHS, function)
    }

    /// The member of the runtime's `CStr` that gives what `function` views, or the text of a view,
    /// where its bytes lie, in a crate that reads the address of text.
    pub(crate) fn placed_c_str_member(&self, function: CStrFunction) -> Option<&'static str> {
        if let Some(kept) = self.kept_c_str_member(function) {
            return Some(kept);
        }
        if !self.places_pieces() {
            return None;
        }
        if function == CStrFunction::CStrToStringLossy {
            return Some(self.placed_lossy());
        }
        listed(PLACED_C_STRS, function)
    }

    /// The record of `Index<RangeFrom<usize>> for CStr`, whose C string lies where its bytes do
    /// in a crate that reads the address of text.
    pub(crate) fn c_str_index_from(&self) -> &'static str {
        if self.places_pieces() {
            "PlacedIndexFrom"
        } else {
            "IndexFrom"
        }
    }

    /// Whether the call of `item` on `arguments` gives the text of a view's bytes, where they lie:
    /// `to_str`, `to_string_lossy`, and `TryFrom<&OsStr> for &str`.
    pub(super) fn gives_viewed_text(&self, item: StdItem, arguments: &[&Expression]) -> bool {
        if !self.places_pieces() {
            return false;
        }
        if let StdItem::Num(NumFunction::TryFrom | NumFunction::TryInto) = item {
            arguments.first().is_some_and(|operand| {
                matches!(
                    operand.ty.peel_references(),
                    Type::Std(StdType::Path(PathType::OsStr), _)
                )
            })
        } else if let StdItem::Path(function) = item {
            matches!(
                function,
                PathFunction::OsStrToStr
                    | PathFunction::PathToStr
                    | PathFunction::OsStrToStringLossy
                    | PathFunction::PathToStringLossy
            )
        } else if let StdItem::CStr(function) = item {
            matches!(
                function,
                CStrFunction::CStrToStr | CStrFunction::CStrToStringLossy
            )
        } else {
            false
        }
    }

    /// Whether the operand at `position` of the call of `item` is handed as the `Ref` of the text
    /// it is, which the call views as operating-system text where that lies.
    pub(crate) fn keeps_viewed_text(&self, item: StdItem, position: usize) -> bool {
        let StdItem::Path(function) = item else {
            return false;
        };
        self.places_pieces() && function.viewed_operand() == Some(position)
    }

    /// What the placed call of `item` is handed after its operands: where the bytes it views lie,
    /// for a view made of a slice of bytes.
    pub(crate) fn view_bytes_operands(
        &self,
        item: StdItem,
        arguments: &[&Expression],
        span: SpanId,
    ) -> Vec<JsExpression<'a>> {
        let of_bytes = if let StdItem::Path(function) = item {
            matches!(
                function,
                PathFunction::OsStrFromBytes | PathFunction::OsStrFromEncodedBytes
            )
        } else if let StdItem::CStr(function) = item {
            matches!(
                function,
                CStrFunction::CStrFromBytesWithNul | CStrFunction::CStrFromBytesUntilNul
            )
        } else {
            false
        };
        match arguments.first() {
            Some(bytes) if of_bytes && self.places_pieces() => self.bytes_lying(bytes, span),
            Some(_) | None => Vec::new(),
        }
    }
}
