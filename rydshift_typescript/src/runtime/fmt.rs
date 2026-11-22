//! The names of the runtime's formatting: the `Fmt` namespace, a writer's methods, and the
//! member that holds each formatting trait's record.

use rydshift_ir::std_item::fmt::FmtTrait;

use super::trait_records::TraitRecordMember;

/// A function of the `Fmt` namespace.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum FmtMethod {
    Compose,
    Arg,
    Count,
    /// `to_string` by a value's `Display`, which panics where it fails.
    Display,
    /// What a value's formatting writes, failing or not, as a panic's message shows it.
    Render,
    /// `fmt::Error`, of the `FmtError` namespace.
    Error,
    /// `write!` into a string, which keeps what was written and gives the result.
    WriteString,
    /// The arguments of a template already made.
    Text,
    /// A value of a template, written by its `Display`.
    Shown,
    AsStr,
    DebugStructFieldsFinish,
    DebugTupleFieldsFinish,
    AssertFailed,
    OkUnit,
    /// What a record's formatting method gave, which its type leaves open, as a `fmt::Result`.
    Outcome,
    /// `format!` into a `String` held as an object, of the `RustString` namespace.
    Format,
    /// `to_string`, as the standard library specializes it, of the `RustString` namespace.
    ToString,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum WriterMethod {
    Arguments,
    Text,
    Char,
}

/// The member of a type's namespace that holds its record for a formatting trait.
pub const fn fmt_record(formatting: FmtTrait) -> TraitRecordMember {
    match formatting {
        FmtTrait::Display => TraitRecordMember::Display,
        FmtTrait::Debug => TraitRecordMember::Debug,
        FmtTrait::Octal => TraitRecordMember::Octal,
        FmtTrait::LowerHex => TraitRecordMember::LowerHex,
        FmtTrait::UpperHex => TraitRecordMember::UpperHex,
        FmtTrait::Binary => TraitRecordMember::Binary,
        FmtTrait::LowerExp => TraitRecordMember::LowerExp,
        FmtTrait::UpperExp => TraitRecordMember::UpperExp,
        FmtTrait::Pointer => TraitRecordMember::Pointer,
    }
}
