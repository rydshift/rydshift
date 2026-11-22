//! The C strings of `std::ffi`: `CStr` and `CString`, each held as its bytes with the nul that
//! ends them, the errors of making one, and the functions of each.

use super::StdType;
use crate::types::Type;

/// A type of `std::ffi`'s C strings.
#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, PartialEq, Eq, Hash, Debug)]
#[cfg_attr(not(feature = "exhaustive"), non_exhaustive)]
pub enum CStrType {
    /// `ffi::CStr`, the bytes of a C string with its nul, and `ffi::CString`, which owns them.
    CStr,
    CString,
    /// `ffi::NulError`: where `CString::new` found a nul, and the bytes it was given.
    NulError,
    /// `ffi::FromVecWithNulError`: why `CString::from_vec_with_nul` refused the bytes it gives
    /// back.
    FromVecWithNulError,
    /// `ffi::IntoStringError`: the C string `into_string` found not UTF-8, and where.
    IntoStringError,
    /// `ffi::FromBytesWithNulError`: an interior nul, at its position, or no nul at the end.
    FromBytesWithNulError,
    /// `ffi::FromBytesUntilNulError`: bytes that hold no nul.
    FromBytesUntilNulError,
    /// `ffi::c_str::Display`, what `CStr::display` writes.
    Display,
}

impl CStrType {
    /// The type a definition path names.
    pub fn parse(path: &str) -> Option<Self> {
        Some(match path {
            "core::ffi::c_str::CStr" => Self::CStr,
            "alloc::ffi::c_str::CString" => Self::CString,
            "alloc::ffi::c_str::NulError" => Self::NulError,
            "alloc::ffi::c_str::FromVecWithNulError" => Self::FromVecWithNulError,
            "alloc::ffi::c_str::IntoStringError" => Self::IntoStringError,
            "core::ffi::c_str::FromBytesWithNulError" => Self::FromBytesWithNulError,
            "core::ffi::c_str::FromBytesUntilNulError" => Self::FromBytesUntilNulError,
            "core::ffi::c_str::Display" => Self::Display,
            _ => return None,
        })
    }

    /// Whether it is the bytes of a C string, or what owns them: a `CStr` or a `CString`.
    pub const fn is_text(self) -> bool {
        matches!(self, Self::CStr | Self::CString)
    }
}

parsed_items! {
    /// A function of `std::ffi`'s C strings.
    #[cfg_attr(not(feature = "exhaustive"), non_exhaustive)]
    pub enum CStrFunction {
        CStringNew = "alloc::ffi::c_str::CString::new",
        CStringFromVecWithNul = "alloc::ffi::c_str::CString::from_vec_with_nul",
        CStringIntoString = "alloc::ffi::c_str::CString::into_string",
        CStringIntoBytes = "alloc::ffi::c_str::CString::into_bytes",
        CStringIntoBytesWithNul = "alloc::ffi::c_str::CString::into_bytes_with_nul",
        CStringAsBytes = "alloc::ffi::c_str::CString::as_bytes",
        CStringAsBytesWithNul = "alloc::ffi::c_str::CString::as_bytes_with_nul",
        CStringAsCStr = "alloc::ffi::c_str::CString::as_c_str",
        CStringIntoBoxedCStr = "alloc::ffi::c_str::CString::into_boxed_c_str",
        NulErrorNulPosition = "alloc::ffi::c_str::NulError::nul_position",
        NulErrorIntoVec = "alloc::ffi::c_str::NulError::into_vec",
        FromVecWithNulErrorAsBytes = "alloc::ffi::c_str::FromVecWithNulError::as_bytes",
        FromVecWithNulErrorIntoBytes = "alloc::ffi::c_str::FromVecWithNulError::into_bytes",
        IntoStringErrorIntoCString = "alloc::ffi::c_str::IntoStringError::into_cstring",
        IntoStringErrorUtf8Error = "alloc::ffi::c_str::IntoStringError::utf8_error",
        CStrFromBytesUntilNul = "core::ffi::c_str::CStr::from_bytes_until_nul",
        CStrFromBytesWithNul = "core::ffi::c_str::CStr::from_bytes_with_nul",
        CStrCountBytes = "core::ffi::c_str::CStr::count_bytes",
        CStrIsEmpty = "core::ffi::c_str::CStr::is_empty",
        CStrToBytes = "core::ffi::c_str::CStr::to_bytes",
        CStrToBytesWithNul = "core::ffi::c_str::CStr::to_bytes_with_nul",
        CStrToStr = "core::ffi::c_str::CStr::to_str",
        CStrDisplay = "core::ffi::c_str::CStr::display",
        CStrAsCStr = "core::ffi::c_str::CStr::as_c_str",
        CStrToStringLossy = "core::ffi::c_str::CStr::to_string_lossy",
        CStrIntoCString = "core::ffi::c_str::CStr::into_c_string",
        CStrBytes = "core::ffi::c_str::CStr::bytes",
    }
}

/// What the runtime's function of a C string function is.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum CStrLowering {
    /// What it is handed, as it is: the same bytes, held the same way.
    Same,
    /// A function of the runtime's `CStr` namespace, handed the operands.
    Runtime(&'static str),
    /// `CString::new`, handed its operand made a vector by the `Into<Vec<u8>>` it is bound by.
    New,
    /// A function whose result holds a `String`, held as the program holds strings.
    Text(CStrText),
}

/// A C string function whose result holds a `String`.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum CStrText {
    /// `into_string`, a `String` or the error that holds the C string.
    IntoString,
    /// `to_string_lossy`, a `Cow<str>`.
    ToStringLossy,
}

impl CStrFunction {
    /// How the function is lowered.
    pub const fn lowering(self) -> CStrLowering {
        use CStrLowering::{New, Runtime, Same, Text};
        match self {
            Self::CStringNew => New,
            Self::CStringAsCStr | Self::CStrAsCStr | Self::CStrDisplay => Same,
            Self::CStringFromVecWithNul => Runtime("fromVecWithNul"),
            Self::CStringIntoString => Text(CStrText::IntoString),
            Self::CStrToStringLossy => Text(CStrText::ToStringLossy),
            Self::CStringIntoBytes => Runtime("intoBytes"),
            Self::CStringIntoBytesWithNul => Runtime("intoBytesWithNul"),
            Self::CStringAsBytes | Self::CStrToBytes => Runtime("toBytes"),
            Self::CStringAsBytesWithNul | Self::CStrToBytesWithNul => Runtime("toBytesWithNul"),
            Self::CStringIntoBoxedCStr => Runtime("intoBoxed"),
            Self::NulErrorNulPosition => Runtime("nulPosition"),
            Self::NulErrorIntoVec => Runtime("nulErrorIntoVec"),
            Self::FromVecWithNulErrorAsBytes => Runtime("fromVecErrorAsBytes"),
            Self::FromVecWithNulErrorIntoBytes => Runtime("fromVecErrorIntoBytes"),
            Self::IntoStringErrorIntoCString => Runtime("intoCString"),
            Self::IntoStringErrorUtf8Error => Runtime("utf8Error"),
            Self::CStrFromBytesUntilNul => Runtime("fromBytesUntilNul"),
            Self::CStrFromBytesWithNul => Runtime("fromBytesWithNul"),
            Self::CStrCountBytes => Runtime("countBytes"),
            Self::CStrIsEmpty => Runtime("isEmpty"),
            Self::CStrToStr => Runtime("toStr"),
            Self::CStrIntoCString => Runtime("fromBoxed"),
            Self::CStrBytes => Runtime("bytes"),
        }
    }
}

/// The C string type `ty` is, behind its references.
pub fn c_str_type(ty: &Type) -> Option<CStrType> {
    if let Type::Std(StdType::CStr(kind), _) = ty.peel_references() {
        Some(*kind)
    } else {
        None
    }
}

/// Whether `ty`, behind its references, is the bytes of a C string or what holds them: a `CStr`,
/// a `CString`, or a box, an `Rc` or a `Cow` of a `CStr`.
pub fn holds_c_text(ty: &Type) -> bool {
    let text = |ty: &Type| c_str_type(ty).is_some_and(CStrType::is_text);
    let peeled = ty.peel_references();
    text(peeled)
        || matches!(peeled, Type::Std(StdType::Box | StdType::Rc | StdType::Cow, held)
            if held.first().is_some_and(text))
}
