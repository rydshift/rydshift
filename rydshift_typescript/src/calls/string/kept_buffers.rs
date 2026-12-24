//! Owned conversions that hand a buffer on, in a crate that reads where text or bytes lie
//! (`string/kept-buffers.ts`): a `String` made of a vector, a vector, `OsString` or `PathBuf` made
//! of a `String`, and a C string's bytes lie where the buffer they were made of did, as Rust's
//! reuse it. A crate that reads neither keeps the plain conversions.

use rydshift_ir::std_item::c_str::CStrFunction;
use rydshift_ir::std_item::library::LibraryFunction;
use rydshift_ir::std_item::path::PathFunction;
use rydshift_ir::types::{IntType, Ty, Type};

use super::super::super::TsCodegen;
use super::placed_made::listed;

/// The library's functions that make a string of a vector's buffer or a vector of a string's, with
/// the member of the runtime's `RustString` that keeps where it lies.
const KEPT_LIBRARY: &[(LibraryFunction, &str)] = &[
    (LibraryFunction::StringIntoBytes, "placedIntoBytes"),
    (LibraryFunction::StringFromUtf8, "placedFromUtf8"),
    (
        LibraryFunction::StringFromUtf8Unchecked,
        "placedFromUtf8Unchecked",
    ),
];

/// The path functions that make a string of an `OsString`'s buffer, with the runtime's member.
const KEPT_PATHS: &[(PathFunction, &str)] = &[
    (PathFunction::OsStringIntoString, "placedIntoRustString"),
    (PathFunction::PathBufIntoString, "placedIntoRustString"),
];

/// The C string functions that make a vector of a C string's buffer, with the runtime's member.
const KEPT_C_BYTES: &[(CStrFunction, &str)] = &[
    (CStrFunction::CStringIntoBytes, "placedIntoBytes"),
    (
        CStrFunction::CStringIntoBytesWithNul,
        "placedIntoBytesWithNul",
    ),
    (CStrFunction::CStringFromVecWithNul, "placedFromVecWithNul"),
];

/// The C string functions that make a string of a C string's buffer, with the runtime's member.
const KEPT_C_STRINGS: &[(CStrFunction, &str)] =
    &[(CStrFunction::CStringIntoString, "placedIntoRustString")];

impl TsCodegen<'_, '_> {
    /// Whether the crate's owned conversions keep where the buffer they hand on lies: where it
    /// reads where text, a byte or a slice of bytes lies.
    fn keeps_buffers(&self) -> bool {
        let byte = Type::Int(IntType::U8);
        let addressed = self.addressed.own();
        self.places_pieces()
            || addressed.holds(&byte)
            || addressed.holds(&Type::Slice(Ty::new(byte)))
    }

    /// The same for a conversion that makes or takes a `String`, which has a buffer to keep only
    /// where the program holds strings as objects.
    fn keeps_string_buffers(&self) -> bool {
        self.holds_string_objects() && self.keeps_buffers()
    }

    /// The member of the runtime's `RustString` that makes `function`'s string or vector where the
    /// buffer it was made of lies.
    pub(crate) fn kept_library_member(&self, function: LibraryFunction) -> Option<&'static str> {
        listed(KEPT_LIBRARY, function).filter(|_| self.keeps_string_buffers())
    }

    /// `Vec::from` of a `String`, where its buffer lies.
    pub(crate) fn kept_string_bytes(&self) -> Option<&'static str> {
        self.keeps_string_buffers().then_some("placedIntoBytes")
    }

    /// `OsString::from` and `PathBuf::from` of a `String`, where its buffer lies.
    pub(crate) fn kept_os_string_of_string(&self) -> Option<&'static str> {
        self.keeps_string_buffers()
            .then_some("placedFromRustString")
    }

    /// The member of the runtime's `OsStr` that makes `function`'s string where the buffer lies.
    pub(super) fn kept_path_member(&self, function: PathFunction) -> Option<&'static str> {
        listed(KEPT_PATHS, function).filter(|_| self.keeps_string_buffers())
    }

    /// The member of the runtime's `CStr` that makes `function`'s vector or string in the C
    /// string's buffer.
    pub(crate) fn kept_c_str_member(&self, function: CStrFunction) -> Option<&'static str> {
        listed(KEPT_C_BYTES, function)
            .filter(|_| self.keeps_buffers())
            .or_else(|| listed(KEPT_C_STRINGS, function).filter(|_| self.keeps_string_buffers()))
    }
}
