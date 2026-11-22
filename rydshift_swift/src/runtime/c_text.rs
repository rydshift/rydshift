//! The runtime's C strings: the functions and witnesses of `CStr` and `CString`, and the errors
//! of making one.

use super::MODULE;
use crate::swift::{Expression, Type};

/// A declaration of the runtime's C strings.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum CText {
    CStrs,
    NulError,
    FromVecWithNulError,
    IntoStringError,
    FromBytesWithNulError,
    FromBytesUntilNulError,
}

impl CText {
    const fn as_str(self) -> &'static str {
        match self {
            CText::CStrs => "CStrs",
            CText::NulError => "NulError",
            CText::FromVecWithNulError => "FromVecWithNulError",
            CText::IntoStringError => "IntoStringError",
            CText::FromBytesWithNulError => "FromBytesWithNulError",
            CText::FromBytesUntilNulError => "FromBytesUntilNulError",
        }
    }

    /// The declaration as a value, whose static members generated code calls.
    pub(crate) fn value(self) -> Expression {
        Expression::path(MODULE, &[self.as_str()])
    }

    /// The declaration as a type, with `arguments`.
    pub(crate) fn ty(self, arguments: Vec<Type>) -> Type {
        Type::Named {
            path: vec![MODULE.to_owned(), self.as_str().to_owned()],
            arguments,
        }
    }
}
