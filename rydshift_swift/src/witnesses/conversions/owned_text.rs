//! The witnesses of the `From`s that make a string of borrowed text, in a crate that reads where
//! text lies (`string/OwnedBytes.swift`): the copy is in storage of its own, as the buffer Rust
//! allocates for it is.

use rydshift_ir::std_item::StdType;
use rydshift_ir::types::Type;

use super::super::runtime_type;
use super::from::text_read;
use crate::SwiftCodegen;
use crate::runtime::{Conversion, Runtime};
use crate::swift::Type as SwiftType;

impl SwiftCodegen<'_> {
    /// The witness of the `From` of `target` of `source` that copies borrowed text into storage
    /// of its own, where the crate reads where text lies; `None` where it is another conversion,
    /// or the crate reads no text's.
    pub(super) fn placed_owned_text_from(&self, source: &Type, target: &Type) -> Option<SwiftType> {
        let cow_of_text =
            matches!(source, Type::Std(StdType::Cow, parts) if parts.first() == Some(&Type::Str));
        let family = match target {
            Type::Std(StdType::String, _) if cow_of_text => {
                runtime_type(Runtime::Conversion(Conversion::StringOfCow), Vec::new())
            }
            Type::Std(StdType::String, _) if matches!(source, Type::Reference { .. }) => {
                let reader = Conversion::read(text_read(source)?, Vec::new());
                runtime_type(Runtime::Conversion(Conversion::StringOfText), vec![reader])
            }
            Type::Std(StdType::Box, held) if cow_of_text && held.first() == Some(&Type::Str) => {
                runtime_type(Runtime::Conversion(Conversion::BoxOfCowText), Vec::new())
            }
            Type::Unit
            | Type::Never
            | Type::Bool
            | Type::Char
            | Type::Str
            | Type::Int(_)
            | Type::Float(_)
            | Type::Reference { .. }
            | Type::RawPointer { .. }
            | Type::Tuple(_)
            | Type::Array { .. }
            | Type::Slice(_)
            | Type::Function { .. }
            | Type::TraitObject(_)
            | Type::Adt(..)
            | Type::Std(..)
            | Type::Parameter(_)
            | Type::Projection { .. }
            | Type::Host(_) => return None,
        };
        if !self.places_viewed_text() {
            return None;
        }
        Some(family.member("Placed", Vec::new()))
    }
}
