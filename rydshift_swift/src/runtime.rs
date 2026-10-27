//! What generated code names of the `RydshiftMirror` runtime.

use crate::swift::{Expression, Type};

/// The Swift module of the runtime.
pub(crate) const MODULE: &str = "RydshiftMirror";

/// A declaration of the runtime that generated code names.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Runtime {
    Argument,
    Arguments,
    Arrays,
    Boolean,
    Borrowed,
    Bounds,
    Box,
    Char,
    CharTryFromError,
    Chars,
    CloneWitness,
    Copied,
    CopyWitness,
    DebugWitness,
    DefaultWitness,
    DisplayWitness,
    DynDebug,
    Elements,
    Floating,
    FmtError,
    FmtResult,
    Formatter,
    Holds,
    FromFn,
    Integer,
    Io,
    Iter,
    Iterating,
    IteratorWitness,
    Live,
    MutRef,
    Option,
    OrdWitness,
    Ordered,
    Ordering,
    Panic,
    Panics,
    ParseBoolError,
    ParseCharError,
    ParseFloatError,
    ParseIntError,
    PartialEqWitness,
    PartialOrdWitness,
    Peekable,
    Piece,
    Placeholder,
    Primitive,
    RustRange,
    RustRangeInclusive,
    RustResult,
    RustString,
    Slices,
    Stepped,
    Str,
    Successors,
    Tuple1,
    TupleClone,
    TupleCopy,
    TupleDefault,
    TupleDebug,
    TupleOrd,
    TuplePartialEq,
    TuplePartialOrd,
    TryFromIntError,
    Unit,
    Vec,
}

impl Runtime {
    pub(crate) const fn as_str(self) -> &'static str {
        match self {
            Runtime::Argument => "Argument",
            Runtime::Arguments => "Arguments",
            Runtime::Arrays => "Arrays",
            Runtime::Boolean => "Boolean",
            Runtime::Borrowed => "Borrowed",
            Runtime::Bounds => "Bounds",
            Runtime::Box => "Box",
            Runtime::Char => "Char",
            Runtime::CharTryFromError => "CharTryFromError",
            Runtime::Chars => "Chars",
            Runtime::CloneWitness => "CloneWitness",
            Runtime::Copied => "Copied",
            Runtime::CopyWitness => "CopyWitness",
            Runtime::DebugWitness => "DebugWitness",
            Runtime::DefaultWitness => "DefaultWitness",
            Runtime::DisplayWitness => "DisplayWitness",
            Runtime::DynDebug => "DynDebug",
            Runtime::Elements => "Elements",
            Runtime::Floating => "Floating",
            Runtime::FmtError => "FmtError",
            Runtime::FmtResult => "FmtResult",
            Runtime::Formatter => "Formatter",
            Runtime::Holds => "Holds",
            Runtime::FromFn => "FromFn",
            Runtime::Integer => "Integer",
            Runtime::Io => "Io",
            Runtime::Iter => "Iter",
            Runtime::Iterating => "Iterating",
            Runtime::IteratorWitness => "IteratorWitness",
            Runtime::Live => "Live",
            Runtime::MutRef => "MutRef",
            Runtime::Option => "Option",
            Runtime::OrdWitness => "OrdWitness",
            Runtime::Ordered => "Ordered",
            Runtime::Ordering => "Ordering",
            Runtime::Panic => "Panic",
            Runtime::Panics => "Panics",
            Runtime::ParseBoolError => "ParseBoolError",
            Runtime::ParseCharError => "ParseCharError",
            Runtime::ParseFloatError => "ParseFloatError",
            Runtime::ParseIntError => "ParseIntError",
            Runtime::PartialEqWitness => "PartialEqWitness",
            Runtime::PartialOrdWitness => "PartialOrdWitness",
            Runtime::Peekable => "Peekable",
            Runtime::Piece => "Piece",
            Runtime::Placeholder => "Placeholder",
            Runtime::Primitive => "Primitive",
            Runtime::RustRange => "RustRange",
            Runtime::RustRangeInclusive => "RustRangeInclusive",
            Runtime::RustResult => "RustResult",
            Runtime::RustString => "RustString",
            Runtime::Slices => "Slices",
            Runtime::Stepped => "Stepped",
            Runtime::Str => "Str",
            Runtime::Successors => "Successors",
            Runtime::Tuple1 => "Tuple1",
            Runtime::TupleClone => "TupleClone",
            Runtime::TupleCopy => "TupleCopy",
            Runtime::TupleDefault => "TupleDefault",
            Runtime::TupleDebug => "TupleDebug",
            Runtime::TupleOrd => "TupleOrd",
            Runtime::TuplePartialEq => "TuplePartialEq",
            Runtime::TuplePartialOrd => "TuplePartialOrd",
            Runtime::TryFromIntError => "TryFromIntError",
            Runtime::Unit => "Unit",
            Runtime::Vec => "Vec",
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
