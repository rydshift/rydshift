//! Which methods of the standard library's traits a witness has, by what name, and what each is
//! handed beside its operands.

use rydshift_ir::call::std_methods::{RangeBoundsMethod, StdTraitMethodName, WakeMethod};
use rydshift_ir::std_item::fmt::Written;
use rydshift_ir::std_item::io::{BufReadMethod, IoReadMethod, IoWriteMethod, SeekMethod};
use rydshift_ir::std_item::traits::ViewTrait;

/// The name of `method` in the runtime's protocol of its trait, where a call goes through one.
pub(super) fn witnessed_name(method: StdTraitMethodName) -> Option<&'static str> {
    Some(match method {
        StdTraitMethodName::From => "from",
        StdTraitMethodName::Into => "into",
        StdTraitMethodName::TryFrom => "tryFrom",
        StdTraitMethodName::TryInto => "tryInto",
        StdTraitMethodName::FromStr => "fromStr",
        StdTraitMethodName::ToString => "toString",
        StdTraitMethodName::ToOwned => "toOwned",
        StdTraitMethodName::Report => "report",
        StdTraitMethodName::Wake(WakeMethod::Wake) => "wake",
        StdTraitMethodName::Wake(WakeMethod::WakeByRef) => "wakeByRef",
        StdTraitMethodName::BuildHasher => "buildHasher",
        StdTraitMethodName::Descriptor(descriptor) => descriptor.runtime_method(),
        StdTraitMethodName::HashOne => "hashOne",
        StdTraitMethodName::Deref => "deref",
        StdTraitMethodName::DerefMut => "derefMut",
        StdTraitMethodName::Index => "index",
        StdTraitMethodName::IndexMut => "indexMut",
        StdTraitMethodName::IntoIterator => "intoIter",
        StdTraitMethodName::View(ViewTrait::AsRef) => "asRef",
        StdTraitMethodName::View(ViewTrait::AsMut) => "asMut",
        StdTraitMethodName::View(ViewTrait::Borrow) => "borrow",
        StdTraitMethodName::View(ViewTrait::BorrowMut) => "borrowMut",
        StdTraitMethodName::FromIterator => "fromIter",
        StdTraitMethodName::Sum => "sum",
        StdTraitMethodName::Product => "product",
        StdTraitMethodName::Extend => "extend",
        StdTraitMethodName::ExtendOne => "extendOne",
        StdTraitMethodName::ExtendReserve => "extendReserve",
        StdTraitMethodName::Source => "source",
        StdTraitMethodName::Description => "description",
        StdTraitMethodName::Cause => "cause",
        StdTraitMethodName::Write(Written::Arguments) => "writeFmt",
        StdTraitMethodName::Write(Written::Text) => "writeStr",
        StdTraitMethodName::Write(Written::Char) => "writeChar",
        StdTraitMethodName::IoWrite(IoWriteMethod::Write) => "write",
        StdTraitMethodName::IoWrite(IoWriteMethod::WriteAll) => "writeAll",
        StdTraitMethodName::IoWrite(IoWriteMethod::WriteFmt) => "writeFmt",
        StdTraitMethodName::IoWrite(IoWriteMethod::Flush) => "flush",
        StdTraitMethodName::IoWrite(IoWriteMethod::WriteVectored) => "writeVectored",
        StdTraitMethodName::IoWrite(IoWriteMethod::IsWriteVectored) => "isWriteVectored",
        StdTraitMethodName::IoWrite(IoWriteMethod::WriteAllVectored) => "writeAllVectored",
        StdTraitMethodName::IoRead(IoReadMethod::Read) => "read",
        StdTraitMethodName::IoRead(IoReadMethod::ReadExact) => "readExact",
        StdTraitMethodName::IoRead(IoReadMethod::ReadToEnd) => "readToEnd",
        StdTraitMethodName::IoRead(IoReadMethod::ReadToString) => "readToString",
        StdTraitMethodName::IoRead(IoReadMethod::ReadVectored) => "readVectored",
        StdTraitMethodName::IoRead(IoReadMethod::IsReadVectored) => "isReadVectored",
        StdTraitMethodName::IoRead(IoReadMethod::ReadBuf) => "readBuf",
        StdTraitMethodName::IoRead(IoReadMethod::ReadBufExact) => "readBufExact",
        StdTraitMethodName::BufRead(BufReadMethod::FillBuf) => "fillBuf",
        StdTraitMethodName::BufRead(BufReadMethod::Consume) => "consume",
        StdTraitMethodName::BufRead(BufReadMethod::ReadUntil) => "readUntil",
        StdTraitMethodName::BufRead(BufReadMethod::SkipUntil) => "skipUntil",
        StdTraitMethodName::BufRead(BufReadMethod::ReadLine) => "readLine",
        StdTraitMethodName::Seek(SeekMethod::Seek) => "seek",
        StdTraitMethodName::Seek(SeekMethod::Rewind) => "rewind",
        StdTraitMethodName::Seek(SeekMethod::StreamPosition) => "streamPosition",
        StdTraitMethodName::Seek(SeekMethod::SeekRelative) => "seekRelative",
        StdTraitMethodName::RangeBounds(RangeBoundsMethod::StartBound) => "startBound",
        StdTraitMethodName::RangeBounds(RangeBoundsMethod::EndBound) => "endBound",
        StdTraitMethodName::RangeBounds(RangeBoundsMethod::Contains) => "contains",
        // The adapters a reader is made into are the runtime's, which `read_adapter` makes.
        StdTraitMethodName::IoRead(
            IoReadMethod::Bytes | IoReadMethod::Chain | IoReadMethod::Take,
        )
        | StdTraitMethodName::BufRead(BufReadMethod::Split | BufReadMethod::Lines)
        | StdTraitMethodName::Hash
        | StdTraitMethodName::Format(_)
        | StdTraitMethodName::TypeId
        | StdTraitMethodName::Hasher(_)
        // `clone_into` hands the witness the place and what drops it (`std_clone_into`).
        | StdTraitMethodName::CloneInto => return None,
    })
}

/// Whether `method` is one of `FromIterator`, `Sum`, `Product` or `Extend`, whose witness takes
/// where it is called.
pub(super) fn gathers(method: StdTraitMethodName) -> bool {
    takes_iterated(method)
        || matches!(
            method,
            StdTraitMethodName::ExtendOne | StdTraitMethodName::ExtendReserve
        )
}

/// Whether `method` is one of `io::Write`, `io::Read`, `io::BufRead` or `io::Seek`, whose witness
/// takes the reader or the writer as a `MutRef`.
pub(super) fn reads_or_writes(method: StdTraitMethodName) -> bool {
    matches!(
        method,
        StdTraitMethodName::IoWrite(_)
            | StdTraitMethodName::IoRead(_)
            | StdTraitMethodName::BufRead(_)
            | StdTraitMethodName::Seek(_)
    )
}

/// Whether `method` makes what it gives, or extends it, of what it takes in: a collection, a
/// sum or a product, which is handed how that is iterated.
pub(super) fn takes_iterated(method: StdTraitMethodName) -> bool {
    match method {
        StdTraitMethodName::FromIterator
        | StdTraitMethodName::Extend
        | StdTraitMethodName::Sum
        | StdTraitMethodName::Product => true,
        StdTraitMethodName::ExtendOne
        | StdTraitMethodName::ExtendReserve
        | StdTraitMethodName::From
        | StdTraitMethodName::Into
        | StdTraitMethodName::Deref
        | StdTraitMethodName::DerefMut
        | StdTraitMethodName::IndexMut
        | StdTraitMethodName::TryFrom
        | StdTraitMethodName::TryInto
        | StdTraitMethodName::IntoIterator
        | StdTraitMethodName::Index
        | StdTraitMethodName::Hash
        | StdTraitMethodName::FromStr
        | StdTraitMethodName::Format(_)
        | StdTraitMethodName::View(_)
        | StdTraitMethodName::ToString
        | StdTraitMethodName::ToOwned
        | StdTraitMethodName::CloneInto
        | StdTraitMethodName::TypeId
        | StdTraitMethodName::Source
        | StdTraitMethodName::Description
        | StdTraitMethodName::Cause
        | StdTraitMethodName::Hasher(_)
        | StdTraitMethodName::Write(_)
        | StdTraitMethodName::IoWrite(_)
        | StdTraitMethodName::IoRead(_)
        | StdTraitMethodName::BufRead(_)
        | StdTraitMethodName::Seek(_)
        | StdTraitMethodName::RangeBounds(_)
        | StdTraitMethodName::Report
        | StdTraitMethodName::Wake(_)
        | StdTraitMethodName::Descriptor(_)
        | StdTraitMethodName::BuildHasher
        | StdTraitMethodName::HashOne => false,
    }
}
