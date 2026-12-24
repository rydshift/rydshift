//! Operating-system text, paths and C strings in a crate that reads where text lies
//! (`path/PlacedPathViews.swift`): each view a call makes is kept beside the bytes it views, so the
//! text `to_str` and `to_string_lossy` give of it is those bytes, which lie where Rust's do. A crate
//! that reads where no text lies keeps the plain forms.
//!
//! Text lies where its bytes do in Swift, so the address of a byte is what reads where text lies.
//! A crate that reads one, or that of text, and makes a view, is generated again holding `str`
//! addressed, which changes nothing else, and makes its views placed from then on.

use rydshift_ir::call::Proof;
use rydshift_ir::expression::Expression;
use rydshift_ir::places::Keeping;
use rydshift_ir::std_item::StdType;
use rydshift_ir::std_item::c_str::CStrFunction;
use rydshift_ir::std_item::item::StdItem;
use rydshift_ir::std_item::path::PathFunction;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::{IntType, Ty, Type};

use crate::SwiftCodegen;
use crate::body::Lowering;
use crate::runtime::{CText, Runtime};
use crate::swift::{Expression as SwiftExpression, Statement};

/// The path functions that give a view, or the text of one, with the placed member of the
/// runtime's `OsStrs` or `Paths`, where the plain form's is.
const PLACED_PATHS: &[(PathFunction, &str)] = &[
    (PathFunction::OsStrToStr, "placedToStr"),
    (PathFunction::PathToStr, "placedToStr"),
    (PathFunction::OsStrToStringLossy, "placedToStringLossy"),
    (PathFunction::PathToStringLossy, "placedToStringLossy"),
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
    // A string made of the buffer lies where it did.
    (PathFunction::OsStringIntoString, "placedIntoString"),
    (PathFunction::PathBufIntoString, "placedIntoString"),
];

/// The C string functions that give the text of a view, with the placed member of `CStrs`.
const PLACED_C_STRS: &[(CStrFunction, &str)] = &[
    (CStrFunction::CStrToStr, "placedToStr"),
    (CStrFunction::CStrToStringLossy, "placedToStringLossy"),
    // What is made of a C string's buffer lies where it did.
    (CStrFunction::CStringIntoBytes, "placedIntoBytes"),
    (
        CStrFunction::CStringIntoBytesWithNul,
        "placedIntoBytesWithNul",
    ),
    (CStrFunction::CStringIntoString, "placedIntoString"),
    (CStrFunction::CStringFromVecWithNul, "placedFromVecWithNul"),
];

/// The member `table` lists for `function`.
fn listed<F: PartialEq + Copy>(table: &[(F, &'static str)], function: F) -> Option<&'static str> {
    table
        .iter()
        .find(|(listed, _)| *listed == function)
        .map(|(_, member)| *member)
}

/// What makes a view of a slice of bytes, the bytes handed as the `MutSlice` that says where they
/// lie: the runtime's value and its placed member.
fn of_bytes(item: StdItem) -> Option<(SwiftExpression, &'static str)> {
    if let StdItem::Path(function) = item {
        matches!(
            function,
            PathFunction::OsStrFromBytes | PathFunction::OsStrFromEncodedBytes
        )
        .then(|| (Runtime::OsStrs.value(), "placedFromBytes"))
    } else if let StdItem::CStr(function) = item {
        listed(
            &[
                (CStrFunction::CStrFromBytesWithNul, "placedFromBytesWithNul"),
                (
                    CStrFunction::CStrFromBytesUntilNul,
                    "placedFromBytesUntilNul",
                ),
            ],
            function,
        )
        .map(|member| (CText::CStrs.value(), member))
    } else {
        None
    }
}

impl SwiftCodegen<'_> {
    /// Whether the crate's views keep where the bytes they view lie: once it holds `str`
    /// addressed. Until then, a crate that reads where text, a byte or a slice of bytes lies is
    /// generated again so.
    pub(crate) fn places_viewed_text(&self) -> bool {
        let text = Type::Str;
        if self.context.addressed.own().holds(&text) {
            return true;
        }
        let byte = Type::Int(IntType::U8);
        let mut addresses = self.context.addresses.borrow_mut();
        addresses.through(text.clone(), text.clone());
        addresses.through(text.clone(), Type::Slice(Ty::new(byte.clone())));
        addresses.through(text, byte);
        false
    }
}

impl<'ir> Lowering<'ir, '_> {
    /// The placed member that gives what `function` views, or the text of a view, where the crate
    /// reads where text lies.
    pub(super) fn placed_path_member(&self, function: PathFunction) -> Option<&'static str> {
        let member = listed(PLACED_PATHS, function)?;
        self.module.places_viewed_text().then_some(member)
    }

    /// The placed member of `CStrs` that gives the text of a C string where it lies.
    pub(super) fn placed_c_str_member(&self, function: CStrFunction) -> Option<&'static str> {
        let member = listed(PLACED_C_STRS, function)?;
        self.module.places_viewed_text().then_some(member)
    }

    /// The placed member of `OsStrs` that views text by `proof`, an `AsRef` of `str` or of a
    /// `String`, kept beside it.
    pub(super) fn placed_text_view(&self, proof: &Proof) -> Option<&'static str> {
        // A reference views through the witness of what it refers to, which takes its own form.
        let viewed = &proof.trait_ref.self_ty;
        let member = if *viewed == Type::Str {
            "placedOfText"
        } else if matches!(viewed, Type::Std(StdType::String, _)) {
            "placedOfString"
        } else {
            return None;
        };
        self.module.places_viewed_text().then_some(member)
    }

    /// The view of a slice of bytes the call of `item` makes, kept beside the bytes where they
    /// lie; `None` where it is made as any other call is, and `Some(None)` once it is refused.
    /// The bytes say where they lie once slices of bytes are addressed, by generating the crate
    /// again.
    pub(super) fn placed_bytes_view(
        &mut self,
        item: StdItem,
        arguments: &'ir [Expression],
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<Option<SwiftExpression>> {
        let (runtime, member) = of_bytes(item)?;
        let bytes = Type::Slice(Ty::new(Type::Int(IntType::U8)));
        let handed = arguments.first()?;
        if !matches!(&handed.ty, Type::Reference { mutable: false, pointee } if **pointee == bytes)
        {
            return None;
        }
        if !self.module.places_viewed_text() {
            return None;
        }
        if !self.module.addressed_slice(&bytes) {
            self.module.context.addresses.borrow_mut().read(&bytes);
            self.unplaced(&bytes, span);
            return None;
        }
        let Some(slice) = self.addressed(handed, Keeping::Elsewhere, out) else {
            return Some(None);
        };
        Some(Some(runtime.member(member).call(vec![slice])))
    }
}
