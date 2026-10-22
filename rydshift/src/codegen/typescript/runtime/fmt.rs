//! The names of the runtime's formatting: the `Fmt` namespace, a writer's methods, and the
//! member that holds each formatting trait's record.

use crate::ir::std_item::fmt::FmtTrait;

use super::ordering::TraitRecordMember;

/// A function of the `Fmt` namespace.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum FmtMethod {
    Compose,
    Arg,
    Count,
    Display,
    AsStr,
    DebugStructFieldsFinish,
    DebugTupleFieldsFinish,
    AssertFailed,
    OkUnit,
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
    }
}
