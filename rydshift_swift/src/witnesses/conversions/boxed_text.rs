//! The witnesses of the `From`s of boxed text in a crate that reads where text lies
//! (`string/BoxedText.swift`): boxed text of borrowed text is a copy in storage of its own, and a
//! string of boxed text is the box's buffer, where it lies.

use rydshift_ir::std_item::StdType;
use rydshift_ir::types::Type;

use super::super::runtime_type;
use super::from::text_read;
use crate::SwiftCodegen;
use crate::runtime::{Conversion, Runtime};
use crate::swift::Type as SwiftType;

/// Whether `ty` is a `Box<str>`.
fn boxed_text(ty: &Type) -> bool {
    matches!(ty, Type::Std(StdType::Box, held) if held.first() == Some(&Type::Str))
}

impl SwiftCodegen<'_> {
    /// The witness of the `From` of `target` of `source` that keeps where boxed text lies, where
    /// the crate reads it; `None` where it is another conversion, or the crate reads no text's.
    pub(super) fn placed_boxed_text_from(&self, source: &Type, target: &Type) -> Option<SwiftType> {
        if !self.places_viewed_text() {
            return None;
        }
        if matches!(target, Type::Std(StdType::String, _)) && boxed_text(source) {
            let witness = runtime_type(Runtime::RustString, Vec::new());
            return Some(witness.member("OfBoxedText", Vec::new()));
        }
        if !boxed_text(target) || !matches!(source, Type::Reference { .. }) {
            return None;
        }
        let reader = Conversion::read(text_read(source)?, Vec::new());
        let boxed = runtime_type(Runtime::Conversion(Conversion::BoxOfText), vec![reader]);
        Some(boxed.member("Placed", Vec::new()))
    }
}
