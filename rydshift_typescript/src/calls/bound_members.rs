//! The member of a standard trait's record that a call through a bound calls.

use rydshift_ir::call::std_methods::StdTraitMethodName;

use super::super::runtime::trait_records::TraitMethod;

/// The member of a record a call of `method` through a bound calls, for the methods whose bounds
/// hand a record of the trait's own.
pub(super) fn bound_member(method: StdTraitMethodName) -> Option<TraitMethod> {
    match method {
        StdTraitMethodName::Deref => Some(TraitMethod::Deref),
        StdTraitMethodName::DerefMut => Some(TraitMethod::DerefMut),
        StdTraitMethodName::Index => Some(TraitMethod::Index),
        StdTraitMethodName::IndexMut => Some(TraitMethod::IndexMut),
        StdTraitMethodName::TryFrom => Some(TraitMethod::TryFrom),
        StdTraitMethodName::TryInto => Some(TraitMethod::TryInto),
        StdTraitMethodName::From
        | StdTraitMethodName::Into
        | StdTraitMethodName::IntoIterator
        | StdTraitMethodName::FromIterator
        | StdTraitMethodName::Hash
        | StdTraitMethodName::FromStr
        | StdTraitMethodName::Format(_)
        | StdTraitMethodName::View(_)
        | StdTraitMethodName::ToString
        | StdTraitMethodName::ToOwned
        | StdTraitMethodName::CloneInto
        | StdTraitMethodName::Sum
        | StdTraitMethodName::Product
        | StdTraitMethodName::Extend
        | StdTraitMethodName::ExtendOne
        | StdTraitMethodName::ExtendReserve
        | StdTraitMethodName::TypeId
        | StdTraitMethodName::Source
        | StdTraitMethodName::Description
        | StdTraitMethodName::Cause
        | StdTraitMethodName::Hasher(_)
        | StdTraitMethodName::RangeBounds(_)
        | StdTraitMethodName::Wake(_)
        | StdTraitMethodName::Descriptor(_)
        | StdTraitMethodName::HashOne => None,
        StdTraitMethodName::Report => Some(TraitMethod::Report),
        StdTraitMethodName::BuildHasher => Some(TraitMethod::BuildHasher),
        StdTraitMethodName::Write(written) => Some(TraitMethod::of_written(written)),
        StdTraitMethodName::IoWrite(written) => Some(TraitMethod::of_io_written(written)),
        StdTraitMethodName::IoRead(read) => TraitMethod::of_io_read(read),
        StdTraitMethodName::BufRead(read) => TraitMethod::of_buf_read(read),
        StdTraitMethodName::Seek(seek) => Some(TraitMethod::of_seek(seek)),
    }
}
