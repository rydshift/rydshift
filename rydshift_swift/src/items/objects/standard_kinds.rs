//! The traits of the standard library's whose trait object is the runtime's, and what each
//! object is made with.

use rydshift_ir::operator::BinaryOp;
use rydshift_ir::std_item::StdTrait;
use rydshift_ir::std_item::fmt::FmtTrait;
use rydshift_ir::std_item::traits::ViewTrait;

use super::shape::Formatted;
use crate::runtime::dyn_witness::DynWitness;
use crate::runtime::{Descriptors, LentDescriptor, Reading, Runtime};

/// A trait of the standard library's whose trait object is the runtime's.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Standard {
    Format(FmtTrait),
    Error,
    Hasher,
    /// What makes a hasher, whose object gives the hasher its value makes.
    BuildHasher,
    IoWrite,
    IoRead,
    BufRead,
    Seek,
    FmtWrite,
    View(ViewTrait),
    ToString,
    PartialEq,
    PartialOrd,
    Deref,
    DerefMut,
    Index,
    IndexMut,
    /// A compound assignment, which changes the place it was made from.
    Assign(BinaryOp),
    /// A future, whose object is the runtime's, polling the value where it is.
    Future,
    Any,
    /// A trait of descriptors whose method the object calls.
    Descriptor(LentDescriptor),
    /// An object no call reaches into: of auto traits alone, which Rust names by the first of
    /// them, or of an operator that takes its operands by value, which an unsized value cannot be.
    Auto,
}

impl Standard {
    pub(super) fn of(trait_id: StdTrait) -> Option<Standard> {
        if let StdTrait::Fmt(format) = trait_id {
            Some(Standard::Format(format))
        } else if trait_id == StdTrait::Error {
            Some(Standard::Error)
        } else if trait_id == StdTrait::Hasher {
            Some(Standard::Hasher)
        } else if trait_id == StdTrait::BuildHasher {
            Some(Standard::BuildHasher)
        } else if trait_id == StdTrait::IoWrite {
            Some(Standard::IoWrite)
        } else if trait_id == StdTrait::IoRead {
            Some(Standard::IoRead)
        } else if trait_id == StdTrait::BufRead {
            Some(Standard::BufRead)
        } else if trait_id == StdTrait::Seek {
            Some(Standard::Seek)
        } else if trait_id == StdTrait::FmtWrite {
            Some(Standard::FmtWrite)
        } else if let StdTrait::View(view) = trait_id {
            Some(Standard::View(view))
        } else if trait_id == StdTrait::ToString {
            Some(Standard::ToString)
        } else if trait_id == StdTrait::PartialEq {
            Some(Standard::PartialEq)
        } else if trait_id == StdTrait::PartialOrd {
            Some(Standard::PartialOrd)
        } else if trait_id == StdTrait::Deref {
            Some(Standard::Deref)
        } else if trait_id == StdTrait::DerefMut {
            Some(Standard::DerefMut)
        } else if trait_id == StdTrait::Index {
            Some(Standard::Index)
        } else if trait_id == StdTrait::IndexMut {
            Some(Standard::IndexMut)
        } else if trait_id == StdTrait::Any {
            Some(Standard::Any)
        } else if trait_id == StdTrait::Future {
            Some(Standard::Future)
        } else if let StdTrait::Assign(op) = trait_id {
            Some(Standard::Assign(op))
        } else if let StdTrait::Descriptor(descriptor) = trait_id
            && let Some(lent) = LentDescriptor::of(descriptor)
        {
            Some(Standard::Descriptor(lent))
        } else if trait_id.object_only_holds() {
            Some(Standard::Auto)
        } else {
            None
        }
    }

    /// Whether a trait object of the crate's whose trait has this trait as a supertrait makes
    /// the runtime's object of it of the value it was made of, which generic code bound by it,
    /// and an upcast to it, is handed (`viewed.rs`).
    pub(super) fn viewed(self) -> bool {
        match self {
            Standard::Format(_)
            | Standard::Hasher
            | Standard::BuildHasher
            | Standard::IoWrite
            | Standard::IoRead
            | Standard::BufRead
            | Standard::Seek
            | Standard::FmtWrite
            | Standard::View(_)
            | Standard::ToString
            | Standard::PartialEq
            | Standard::PartialOrd
            | Standard::Deref
            | Standard::DerefMut
            | Standard::Index
            | Standard::IndexMut
            | Standard::Assign(_)
            | Standard::Future
            | Standard::Descriptor(_) => true,
            Standard::Error | Standard::Any | Standard::Auto => false,
        }
    }

    /// Whether the runtime's object says where the value it was made of lies, which a pointer to
    /// it has as its address: each but a future, which is the runtime's future of what it gives.
    pub(crate) fn placed(self) -> bool {
        match self {
            Standard::Future => false,
            Standard::Format(_)
            | Standard::Error
            | Standard::Hasher
            | Standard::BuildHasher
            | Standard::IoWrite
            | Standard::IoRead
            | Standard::BufRead
            | Standard::Seek
            | Standard::FmtWrite
            | Standard::View(_)
            | Standard::ToString
            | Standard::PartialEq
            | Standard::PartialOrd
            | Standard::Deref
            | Standard::DerefMut
            | Standard::Index
            | Standard::IndexMut
            | Standard::Assign(_)
            | Standard::Any
            | Standard::Auto
            | Standard::Descriptor(_) => true,
        }
    }

    /// The runtime's type of the object.
    pub(super) fn runtime(self) -> Runtime {
        match self {
            Standard::Format(FmtTrait::Debug) => Runtime::Dyn(DynWitness::Debug),
            Standard::Format(FmtTrait::Display) => Runtime::Dyn(DynWitness::Display),
            Standard::Format(FmtTrait::Octal) => Runtime::Dyn(DynWitness::Octal),
            Standard::Format(FmtTrait::LowerHex) => Runtime::Dyn(DynWitness::LowerHex),
            Standard::Format(FmtTrait::UpperHex) => Runtime::Dyn(DynWitness::UpperHex),
            Standard::Format(FmtTrait::Binary) => Runtime::Dyn(DynWitness::Binary),
            Standard::Format(FmtTrait::LowerExp) => Runtime::Dyn(DynWitness::LowerExp),
            Standard::Format(FmtTrait::UpperExp) => Runtime::Dyn(DynWitness::UpperExp),
            Standard::Format(FmtTrait::Pointer) => Runtime::Dyn(DynWitness::Pointer),
            Standard::Error => Runtime::Dyn(DynWitness::Error),
            Standard::Hasher => Runtime::Dyn(DynWitness::Hasher),
            Standard::BuildHasher => Runtime::Dyn(DynWitness::BuildHasher),
            Standard::IoWrite => Runtime::Dyn(DynWitness::IoWrite),
            Standard::IoRead => Runtime::Reading(Reading::DynIoRead),
            Standard::BufRead => Runtime::Reading(Reading::DynBufRead),
            Standard::Seek => Runtime::Reading(Reading::DynSeek),
            Standard::FmtWrite => Runtime::Dyn(DynWitness::FmtWrite),
            Standard::View(ViewTrait::AsRef) => Runtime::Dyn(DynWitness::AsRef),
            Standard::View(ViewTrait::Borrow) => Runtime::Dyn(DynWitness::Borrow),
            Standard::View(ViewTrait::AsMut) => Runtime::Dyn(DynWitness::AsMut),
            Standard::View(ViewTrait::BorrowMut) => Runtime::Dyn(DynWitness::BorrowMut),
            Standard::ToString => Runtime::Dyn(DynWitness::ToString),
            Standard::PartialEq => Runtime::Dyn(DynWitness::PartialEq),
            Standard::PartialOrd => Runtime::Dyn(DynWitness::PartialOrd),
            Standard::Deref => Runtime::Dyn(DynWitness::Deref),
            Standard::DerefMut => Runtime::Dyn(DynWitness::DerefMut),
            Standard::Index => Runtime::Dyn(DynWitness::Index),
            Standard::IndexMut => Runtime::Dyn(DynWitness::IndexMut),
            Standard::Assign(_) => Runtime::Dyn(DynWitness::Assign),
            Standard::Future => Runtime::Future,
            Standard::Any => Runtime::Dyn(DynWitness::Any),
            Standard::Auto => Runtime::Dyn(DynWitness::Auto),
            Standard::Descriptor(lent) => Runtime::Descriptors(Descriptors::Object(lent)),
        }
    }

    /// Whether the object calls a method of the value it was made of, or reads it.
    pub(super) fn reads(self) -> bool {
        match self {
            Standard::Format(_)
            | Standard::Error
            | Standard::Hasher
            | Standard::BuildHasher
            | Standard::IoWrite
            | Standard::IoRead
            | Standard::BufRead
            | Standard::Seek
            | Standard::FmtWrite
            | Standard::View(_)
            | Standard::ToString
            | Standard::PartialEq
            | Standard::PartialOrd
            | Standard::Deref
            | Standard::DerefMut
            | Standard::Index
            | Standard::IndexMut
            | Standard::Assign(_)
            | Standard::Future
            | Standard::Any
            | Standard::Descriptor(_) => true,
            Standard::Auto => false,
        }
    }

    /// The traits of `std::fmt` whose witness the object has, in the order it is made with their
    /// `fmt`.
    pub(super) fn formats(self) -> &'static [Formatted] {
        match self {
            Standard::Format(FmtTrait::Debug) => &[Formatted::Debug],
            Standard::Format(FmtTrait::Display) => &[Formatted::Display],
            Standard::Format(
                FmtTrait::Octal
                | FmtTrait::LowerHex
                | FmtTrait::UpperHex
                | FmtTrait::Binary
                | FmtTrait::LowerExp
                | FmtTrait::UpperExp
                | FmtTrait::Pointer,
            ) => &[],
            Standard::Error => &[Formatted::Display, Formatted::Debug],
            Standard::Hasher
            | Standard::BuildHasher
            | Standard::IoWrite
            | Standard::IoRead
            | Standard::BufRead
            | Standard::Seek
            | Standard::FmtWrite
            | Standard::View(_)
            | Standard::ToString
            | Standard::PartialEq
            | Standard::PartialOrd
            | Standard::Deref
            | Standard::DerefMut
            | Standard::Index
            | Standard::IndexMut
            | Standard::Assign(_)
            | Standard::Future
            | Standard::Any
            | Standard::Descriptor(_)
            | Standard::Auto => &[],
        }
    }

    /// The member of the object's runtime type that is its own impl of `asked`, the object's
    /// trait or a supertrait it stands on, where it is a comparison, dereference or indexing.
    pub(super) fn own_witness(self, asked: StdTrait) -> Option<&'static str> {
        let owned: &[(StdTrait, &'static str)] = match self {
            Standard::PartialEq => &[(StdTrait::PartialEq, "PartialEq")],
            Standard::PartialOrd => &[
                (StdTrait::PartialOrd, "PartialOrd"),
                (StdTrait::PartialEq, "PartialEq"),
            ],
            Standard::Deref => &[(StdTrait::Deref, "Deref")],
            Standard::DerefMut => &[(StdTrait::DerefMut, "DerefMut"), (StdTrait::Deref, "Deref")],
            Standard::Index => &[(StdTrait::Index, "Index")],
            Standard::IndexMut => &[(StdTrait::IndexMut, "IndexMut"), (StdTrait::Index, "Index")],
            Standard::Format(_)
            | Standard::Error
            | Standard::Hasher
            | Standard::BuildHasher
            | Standard::IoWrite
            | Standard::IoRead
            | Standard::BufRead
            | Standard::Seek
            | Standard::FmtWrite
            | Standard::View(_)
            | Standard::ToString
            | Standard::Assign(_)
            | Standard::Future
            | Standard::Any
            | Standard::Descriptor(_)
            | Standard::Auto => &[],
        };
        owned
            .iter()
            .find(|(trait_id, _)| *trait_id == asked)
            .map(|(_, member)| *member)
    }

    pub(super) fn format_witness(format: FmtTrait) -> &'static str {
        match format {
            FmtTrait::Display => "Display",
            FmtTrait::Debug => "Debug",
            FmtTrait::Octal => "Octal",
            FmtTrait::LowerHex => "LowerHex",
            FmtTrait::UpperHex => "UpperHex",
            FmtTrait::Binary => "Binary",
            FmtTrait::LowerExp => "LowerExp",
            FmtTrait::UpperExp => "UpperExp",
            FmtTrait::Pointer => "Pointer",
        }
    }
}
