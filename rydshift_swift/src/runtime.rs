//! What generated code names of the `RydshiftMirror` runtime.

use crate::swift::{Expression, Type};

/// The Swift module of the runtime.
pub(crate) const MODULE: &str = "RydshiftMirror";

/// A declaration of the runtime that generated code names.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Runtime {
    Argument,
    Arguments,
    Boolean,
    Char,
    DynDebug,
    FmtError,
    FmtResult,
    Formatter,
    Integer,
    Io,
    MutRef,
    Panic,
    Panics,
    Piece,
    Placeholder,
    RustResult,
    Str,
    Tuple1,
    Unit,
}

impl Runtime {
    pub(crate) const fn as_str(self) -> &'static str {
        match self {
            Runtime::Argument => "Argument",
            Runtime::Arguments => "Arguments",
            Runtime::Boolean => "Boolean",
            Runtime::Char => "Char",
            Runtime::DynDebug => "DynDebug",
            Runtime::FmtError => "FmtError",
            Runtime::FmtResult => "FmtResult",
            Runtime::Formatter => "Formatter",
            Runtime::Integer => "Integer",
            Runtime::Io => "Io",
            Runtime::MutRef => "MutRef",
            Runtime::Panic => "Panic",
            Runtime::Panics => "Panics",
            Runtime::Piece => "Piece",
            Runtime::Placeholder => "Placeholder",
            Runtime::RustResult => "RustResult",
            Runtime::Str => "Str",
            Runtime::Tuple1 => "Tuple1",
            Runtime::Unit => "Unit",
        }
    }

    /// The declaration as a value: `RydshiftMirror.Io`.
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

/// What every function and closure of generated code throws: a panic.
pub(crate) fn panic_type() -> Type {
    Runtime::Panic.ty(Vec::new())
}
