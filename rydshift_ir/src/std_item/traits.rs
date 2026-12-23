//! The standard library's traits: what each is parsed from, and what a bound by it hands on.

use super::StdTrait;
use super::descriptors::DescriptorTrait;
use super::fmt::FmtTrait;
use crate::call::TraitId;
use crate::generics::TraitRef;
use crate::operator::{BinaryOp, UnaryOp};
use crate::types::{AssociatedTypeId, StdAssociatedType, Type};

impl StdTrait {
    /// Whether its method lends a part of its receiver as a shared reference: `Index`, `Deref`,
    /// `AsRef` and `Borrow`, whose callers in the standard library read what it lends.
    pub fn lends_part(self) -> bool {
        matches!(
            self,
            Self::Index | Self::Deref | Self::View(ViewTrait::AsRef | ViewTrait::Borrow)
        )
    }

    /// A trait whose object no call reaches into, which only holds and drops what it was made
    /// of: a marker, or an operator, `Termination`, `IntoIterator` or `SliceIndex`, whose methods
    /// take their receiver by value, which an unsized value cannot be. So is `IntoRawFd`.
    pub const fn object_only_holds(self) -> bool {
        self.is_marker()
            || matches!(
                self,
                Self::Binary(_)
                    | Self::Unary(_)
                    | Self::Termination
                    | Self::IntoIterator
                    | Self::SliceIndex
                    | Self::Descriptor(DescriptorTrait::IntoRawFd)
            )
    }

    /// A trait no record stands for: nothing translated calls a method of it, so a bound by it
    /// hands nothing on.
    pub const fn is_marker(self) -> bool {
        match self {
            Self::Sized
            | Self::MetaSized
            | Self::Eq
            | Self::StructuralPartialEq
            | Self::TrivialClone
            | Self::Destruct
            | Self::Send
            | Self::Sync
            | Self::UnwindSafe
            | Self::RefUnwindSafe
            | Self::Unpin
            | Self::ConstParamTy
            | Self::DerefPure
            | Self::Freeze
            | Self::Tuple
            | Self::FusedIterator
            | Self::TrustedLen
            | Self::AtomicPrimitive => true,
            Self::Fmt(_)
            | Self::Clone
            | Self::Copy
            | Self::PartialEq
            | Self::PartialOrd
            | Self::Ord
            | Self::Hash
            | Self::Hasher
            | Self::FmtWrite
            | Self::IoWrite
            | Self::IoRead
            | Self::BufRead
            | Self::Seek
            | Self::BuildHasher
            | Self::Default
            | Self::Iterator
            | Self::Binary(_)
            | Self::Assign(_)
            | Self::Unary(_)
            | Self::Deref
            | Self::DerefMut
            | Self::Index
            | Self::IndexMut
            | Self::From
            | Self::FromStr
            | Self::TryFrom
            | Self::Into
            | Self::TryInto
            | Self::IntoIterator
            | Self::FromIterator
            | Self::Drop
            | Self::Future
            | Self::Try
            | Self::FromResidual
            | Self::Residual
            | Self::Fn
            | Self::FnMut
            | Self::FnOnce
            | Self::Error
            | Self::Any
            | Self::View(_)
            | Self::ToString
            | Self::ToOwned
            | Self::DoubleEndedIterator
            | Self::ExactSizeIterator
            | Self::Sum
            | Self::Product
            | Self::Extend
            | Self::RangeBounds
            | Self::SliceIndex
            | Self::Termination
            | Self::Wake
            | Self::LocalWake
            | Self::Descriptor(_) => false,
        }
    }

    pub fn parse(path: &str) -> Option<Self> {
        Some(match path {
            "core::fmt::Display" => Self::Fmt(FmtTrait::Display),
            "core::fmt::Debug" => Self::Fmt(FmtTrait::Debug),
            "core::fmt::Octal" => Self::Fmt(FmtTrait::Octal),
            "core::fmt::LowerHex" => Self::Fmt(FmtTrait::LowerHex),
            "core::fmt::UpperHex" => Self::Fmt(FmtTrait::UpperHex),
            "core::fmt::Binary" => Self::Fmt(FmtTrait::Binary),
            "core::fmt::LowerExp" => Self::Fmt(FmtTrait::LowerExp),
            "core::fmt::UpperExp" => Self::Fmt(FmtTrait::UpperExp),
            "core::fmt::Pointer" => Self::Fmt(FmtTrait::Pointer),
            "core::clone::Clone" => Self::Clone,
            "core::marker::Copy" => Self::Copy,
            "core::cmp::PartialEq" => Self::PartialEq,
            "core::cmp::Eq" => Self::Eq,
            "core::cmp::PartialOrd" => Self::PartialOrd,
            "core::cmp::Ord" => Self::Ord,
            "core::hash::Hash" => Self::Hash,
            "core::hash::Hasher" => Self::Hasher,
            "core::fmt::Write" => Self::FmtWrite,
            "core::io::write::Write" | "std::io::Write" => Self::IoWrite,
            "alloc::io::read::Read" | "std::io::Read" => Self::IoRead,
            "alloc::io::buf_read::BufRead" | "std::io::BufRead" => Self::BufRead,
            "core::io::seek::Seek" | "std::io::Seek" => Self::Seek,
            "core::hash::BuildHasher" => Self::BuildHasher,
            "core::default::Default" => Self::Default,
            "core::marker::StructuralPartialEq" => Self::StructuralPartialEq,
            "core::clone::TrivialClone" => Self::TrivialClone,
            "core::iter::traits::iterator::Iterator" => Self::Iterator,
            "core::marker::Freeze" => Self::Freeze,
            "core::marker::Tuple" => Self::Tuple,
            "core::iter::traits::marker::FusedIterator" => Self::FusedIterator,
            "core::iter::traits::marker::TrustedLen" => Self::TrustedLen,
            "core::marker::Sized" => Self::Sized,
            "core::marker::MetaSized" => Self::MetaSized,
            "core::ops::arith::Add" => Self::Binary(BinaryOp::Add),
            "core::ops::arith::Sub" => Self::Binary(BinaryOp::Sub),
            "core::ops::arith::Mul" => Self::Binary(BinaryOp::Mul),
            "core::ops::arith::Div" => Self::Binary(BinaryOp::Div),
            "core::ops::arith::Rem" => Self::Binary(BinaryOp::Rem),
            "core::ops::bit::BitAnd" => Self::Binary(BinaryOp::BitAnd),
            "core::ops::bit::BitOr" => Self::Binary(BinaryOp::BitOr),
            "core::ops::bit::BitXor" => Self::Binary(BinaryOp::BitXor),
            "core::ops::bit::Shl" => Self::Binary(BinaryOp::Shl),
            "core::ops::bit::Shr" => Self::Binary(BinaryOp::Shr),
            "core::ops::arith::AddAssign" => Self::Assign(BinaryOp::Add),
            "core::ops::arith::SubAssign" => Self::Assign(BinaryOp::Sub),
            "core::ops::arith::MulAssign" => Self::Assign(BinaryOp::Mul),
            "core::ops::arith::DivAssign" => Self::Assign(BinaryOp::Div),
            "core::ops::arith::RemAssign" => Self::Assign(BinaryOp::Rem),
            "core::ops::bit::BitAndAssign" => Self::Assign(BinaryOp::BitAnd),
            "core::ops::bit::BitOrAssign" => Self::Assign(BinaryOp::BitOr),
            "core::ops::bit::BitXorAssign" => Self::Assign(BinaryOp::BitXor),
            "core::ops::bit::ShlAssign" => Self::Assign(BinaryOp::Shl),
            "core::ops::bit::ShrAssign" => Self::Assign(BinaryOp::Shr),
            "core::ops::arith::Neg" => Self::Unary(UnaryOp::Neg),
            "core::ops::bit::Not" => Self::Unary(UnaryOp::Not),
            "core::ops::deref::Deref" => Self::Deref,
            "core::ops::deref::DerefMut" => Self::DerefMut,
            "core::ops::index::Index" => Self::Index,
            "core::ops::index::IndexMut" => Self::IndexMut,
            "core::convert::From" => Self::From,
            "core::str::traits::FromStr" => Self::FromStr,
            "core::convert::TryFrom" => Self::TryFrom,
            "core::convert::Into" => Self::Into,
            "core::convert::TryInto" => Self::TryInto,
            "core::iter::traits::collect::IntoIterator" => Self::IntoIterator,
            "core::iter::traits::collect::FromIterator" => Self::FromIterator,
            "core::ops::drop::Drop" => Self::Drop,
            "core::future::future::Future" => Self::Future,
            "core::ops::try_trait::Try" => Self::Try,
            "core::ops::try_trait::FromResidual" => Self::FromResidual,
            "core::ops::try_trait::Residual" => Self::Residual,
            // An async function trait is the function trait of functions that give a future.
            "core::ops::function::Fn" | "core::ops::async_function::AsyncFn" => Self::Fn,
            "core::ops::function::FnMut" | "core::ops::async_function::AsyncFnMut" => Self::FnMut,
            "core::ops::function::FnOnce" | "core::ops::async_function::AsyncFnOnce" => {
                Self::FnOnce
            }
            "core::error::Error" => Self::Error,
            "core::marker::Destruct" => Self::Destruct,
            "core::marker::Send" => Self::Send,
            "core::marker::Sync" => Self::Sync,
            "core::panic::unwind_safe::UnwindSafe" => Self::UnwindSafe,
            "core::panic::unwind_safe::RefUnwindSafe" => Self::RefUnwindSafe,
            "core::marker::Unpin" => Self::Unpin,
            "core::any::Any" => Self::Any,
            "core::marker::ConstParamTy_" => Self::ConstParamTy,
            "core::ops::deref::DerefPure" => Self::DerefPure,
            "alloc::string::ToString" => Self::ToString,
            "alloc::borrow::ToOwned" => Self::ToOwned,
            "core::iter::traits::double_ended::DoubleEndedIterator" => Self::DoubleEndedIterator,
            "core::iter::traits::exact_size::ExactSizeIterator" => Self::ExactSizeIterator,
            "core::iter::traits::accum::Sum" => Self::Sum,
            "core::iter::traits::accum::Product" => Self::Product,
            "core::iter::traits::collect::Extend" => Self::Extend,
            "core::ops::range::RangeBounds" => Self::RangeBounds,
            "core::sync::atomic::AtomicPrimitive" => Self::AtomicPrimitive,
            "std::process::Termination" => Self::Termination,
            "alloc::task::Wake" => Self::Wake,
            "alloc::task::LocalWake" => Self::LocalWake,
            "core::slice::index::SliceIndex" => Self::SliceIndex,
            _ => {
                return ViewTrait::parse(path)
                    .map(Self::View)
                    .or_else(|| DescriptorTrait::parse(path).map(Self::Descriptor));
            }
        })
    }
}

/// A trait whose one method borrows a value as another type, which shares it.
#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, PartialEq, Eq, Hash, Debug)]
#[cfg_attr(not(feature = "exhaustive"), non_exhaustive)]
pub enum ViewTrait {
    AsRef,
    AsMut,
    Borrow,
    BorrowMut,
}

impl ViewTrait {
    pub fn parse(path: &str) -> Option<Self> {
        Some(match path {
            "core::convert::AsRef" => Self::AsRef,
            "core::convert::AsMut" => Self::AsMut,
            "core::borrow::Borrow" => Self::Borrow,
            "core::borrow::BorrowMut" => Self::BorrowMut,
            _ => return None,
        })
    }

    /// The trait whose method `path` names.
    pub fn of_method(path: &str) -> Option<Self> {
        Some(match path {
            "core::convert::AsRef::as_ref" => Self::AsRef,
            "core::convert::AsMut::as_mut" => Self::AsMut,
            "core::borrow::Borrow::borrow" => Self::Borrow,
            "core::borrow::BorrowMut::borrow_mut" => Self::BorrowMut,
            _ => return None,
        })
    }

    /// Whether the method borrows mutably, and gives a mutable borrow.
    pub const fn mutable(self) -> bool {
        match self {
            Self::AsMut | Self::BorrowMut => true,
            Self::AsRef | Self::Borrow => false,
        }
    }
}

impl StdTrait {
    /// The path of a trait of `core` or `std` that has no lang or diagnostic item to be found by.
    pub const fn core_path(self) -> Option<&'static str> {
        Some(match self {
            Self::ExactSizeIterator => "core::iter::traits::exact_size::ExactSizeIterator",
            Self::FusedIterator => "core::iter::traits::marker::FusedIterator",
            Self::TrustedLen => "core::iter::traits::marker::TrustedLen",
            Self::Sum => "core::iter::traits::accum::Sum",
            Self::Product => "core::iter::traits::accum::Product",
            Self::Extend => "core::iter::traits::collect::Extend",
            Self::Hasher => "core::hash::Hasher",
            Self::FmtWrite => "core::fmt::Write",
            Self::IoWrite => "core::io::write::Write",
            Self::IoRead => "alloc::io::read::Read",
            Self::BufRead => "alloc::io::buf_read::BufRead",
            Self::Seek => "core::io::seek::Seek",
            Self::RangeBounds => "core::ops::range::RangeBounds",
            Self::SliceIndex => "core::slice::index::SliceIndex",
            Self::AtomicPrimitive => "core::sync::atomic::AtomicPrimitive",
            Self::Try => "core::ops::try_trait::Try",
            Self::FromResidual => "core::ops::try_trait::FromResidual",
            Self::Residual => "core::ops::try_trait::Residual",
            Self::Descriptor(descriptor) => descriptor.path(),
            Self::LocalWake => "alloc::task::LocalWake",
            Self::Fmt(_)
            | Self::Clone
            | Self::Copy
            | Self::PartialEq
            | Self::Eq
            | Self::PartialOrd
            | Self::Ord
            | Self::Hash
            | Self::BuildHasher
            | Self::Default
            | Self::StructuralPartialEq
            | Self::TrivialClone
            | Self::Iterator
            | Self::Freeze
            | Self::Tuple
            | Self::Sized
            | Self::MetaSized
            | Self::Binary(_)
            | Self::Assign(_)
            | Self::Unary(_)
            | Self::Deref
            | Self::DerefMut
            | Self::Index
            | Self::IndexMut
            | Self::From
            | Self::FromStr
            | Self::TryFrom
            | Self::Into
            | Self::TryInto
            | Self::IntoIterator
            | Self::FromIterator
            | Self::Drop
            | Self::Future
            | Self::Fn
            | Self::FnMut
            | Self::FnOnce
            | Self::Error
            | Self::Destruct
            | Self::Send
            | Self::Sync
            | Self::UnwindSafe
            | Self::RefUnwindSafe
            | Self::Unpin
            | Self::ConstParamTy
            | Self::DerefPure
            | Self::Any
            | Self::Termination
            | Self::Wake
            | Self::View(_)
            | Self::ToString
            | Self::ToOwned
            | Self::DoubleEndedIterator => return None,
        })
    }
}

impl StdTrait {
    /// For a trait whose method gives a borrow of a place (`Deref`, `DerefMut`, `IndexMut`), the
    /// supertrait that names what it borrows, and the associated type it names it by.
    pub const fn place_supertrait(self) -> Option<(Self, StdAssociatedType)> {
        if matches!(self, Self::Deref | Self::DerefMut) {
            Some((Self::Deref, StdAssociatedType::Target))
        } else if matches!(self, Self::IndexMut) {
            Some((Self::Index, StdAssociatedType::Output))
        } else {
            None
        }
    }
}

/// What a record of `bound`, a bound by a trait with a place supertrait, gives a borrow of: the
/// supertrait's associated type of the same type at the same arguments.
pub fn place_projection(bound: &TraitRef) -> Option<Type> {
    let TraitId::Std(trait_id) = bound.trait_id else {
        return None;
    };
    let (supertrait, associated) = trait_id.place_supertrait()?;
    Some(supertrait_projection(bound, supertrait, associated))
}

/// `associated` of `supertrait` of the type `bound` is of, at the arguments of `bound`.
pub fn supertrait_projection(
    bound: &TraitRef,
    supertrait: StdTrait,
    associated: StdAssociatedType,
) -> Type {
    Type::Projection {
        trait_ref: Box::new(TraitRef {
            trait_id: TraitId::Std(supertrait),
            self_ty: bound.self_ty.clone(),
            arguments: bound.arguments.clone(),
        }),
        associated: AssociatedTypeId::Std(associated),
    }
}

#[cfg(test)]
mod tests {
    use super::StdTrait;

    #[test]
    fn parses_standard_marker_traits() {
        assert_eq!(
            StdTrait::parse("core::marker::Freeze"),
            Some(StdTrait::Freeze)
        );
        assert_eq!(
            StdTrait::parse("core::marker::Tuple"),
            Some(StdTrait::Tuple)
        );
        assert_eq!(
            StdTrait::parse("core::iter::traits::marker::TrustedLen"),
            Some(StdTrait::TrustedLen)
        );
    }
}
