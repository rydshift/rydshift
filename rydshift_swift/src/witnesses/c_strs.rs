//! The witnesses of the standard library's impls of C strings: the runtime's `CStrs`, whose
//! values are the bytes of a C string with its nul, and those of the errors of making one.

use rydshift_ir::call::{Proof, TraitId};
use rydshift_ir::std_item::c_str::{CStrType, c_str_type};
use rydshift_ir::std_item::fmt::FmtTrait;
use rydshift_ir::std_item::traits::ViewTrait;
use rydshift_ir::std_item::{StdTrait, StdType};
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::{IntType, Type};

use super::runtime_type;
use crate::SwiftCodegen;
use crate::runtime::{CText, Runtime};
use crate::swift::Type as SwiftType;

/// The runtime's declaration of an error of making a C string.
fn error_runtime(kind: CStrType) -> Option<CText> {
    match kind {
        CStrType::NulError => Some(CText::NulError),
        CStrType::FromVecWithNulError => Some(CText::FromVecWithNulError),
        CStrType::IntoStringError => Some(CText::IntoStringError),
        CStrType::FromBytesWithNulError => Some(CText::FromBytesWithNulError),
        CStrType::FromBytesUntilNulError => Some(CText::FromBytesUntilNulError),
        CStrType::CStr | CStrType::CString | CStrType::Display => None,
    }
}

/// Whether `ty` is the bytes of a C string, a borrow of them or what owns them.
fn text(ty: &Type) -> bool {
    c_str_type(ty).is_some_and(CStrType::is_text)
}

/// Whether `ty` is exactly `kind`, not behind a reference.
fn is(ty: &Type, kind: CStrType) -> bool {
    matches!(ty, Type::Std(StdType::CStr(held), _) if *held == kind)
}

/// Whether `ty` is a box, an `Rc` or a `Cow`, as `holder`, of a `CStr`.
fn holds(ty: &Type, holder: StdType) -> bool {
    matches!(ty, Type::Std(standard, held)
        if *standard == holder && held.first().is_some_and(|inner| is(inner, CStrType::CStr)))
}

/// Whether `ty` is a reference to a `CStr` or to a `CString`.
fn lent(ty: &Type) -> bool {
    matches!(ty, Type::Reference { pointee, .. } if text(pointee))
}

/// The runtime's side of a comparison that reads `ty` as the bytes of a C string.
fn side(ty: &Type) -> Option<Runtime> {
    if text(ty) {
        Some(Runtime::BytesSide)
    } else if holds(ty.peel_references(), StdType::Cow) {
        Some(Runtime::CowSide)
    } else {
        None
    }
}

impl SwiftCodegen<'_> {
    /// The witness of `proof`, a standard impl, where it is one of a C string's or of an error of
    /// making one; `None` for any other.
    pub(super) fn c_str_witness(&self, proof: &Proof, span: SpanId) -> Option<Option<SwiftType>> {
        let TraitId::Std(trait_id) = proof.trait_ref.trait_id else {
            return None;
        };
        let own = &proof.trait_ref.self_ty;
        let argument = proof.trait_ref.types().next();
        let named = |name: &str| Some(Some(CText::CStrs.ty(Vec::new()).member(name, Vec::new())));
        // An error's impls are its runtime type's, each named for its trait.
        if let Some(error) = c_str_type(own).and_then(error_runtime) {
            let name = match trait_id {
                StdTrait::Fmt(FmtTrait::Debug) => "Debug",
                StdTrait::Fmt(FmtTrait::Display) => "Display",
                StdTrait::Clone => "Clone",
                StdTrait::Copy => "Copy",
                StdTrait::PartialEq => "PartialEq",
                StdTrait::Error => "Error",
                StdTrait::Fmt(_)
                | StdTrait::Eq
                | StdTrait::PartialOrd
                | StdTrait::Ord
                | StdTrait::Hash
                | StdTrait::Hasher
                | StdTrait::FmtWrite
                | StdTrait::IoWrite
                | StdTrait::IoRead
                | StdTrait::BufRead
                | StdTrait::Seek
                | StdTrait::BuildHasher
                | StdTrait::Default
                | StdTrait::StructuralPartialEq
                | StdTrait::TrivialClone
                | StdTrait::Iterator
                | StdTrait::Freeze
                | StdTrait::Tuple
                | StdTrait::FusedIterator
                | StdTrait::TrustedLen
                | StdTrait::Sized
                | StdTrait::MetaSized
                | StdTrait::Binary(_)
                | StdTrait::Assign(_)
                | StdTrait::Unary(_)
                | StdTrait::Deref
                | StdTrait::DerefMut
                | StdTrait::Index
                | StdTrait::IndexMut
                | StdTrait::From
                | StdTrait::FromStr
                | StdTrait::TryFrom
                | StdTrait::Into
                | StdTrait::TryInto
                | StdTrait::IntoIterator
                | StdTrait::FromIterator
                | StdTrait::Drop
                | StdTrait::Future
                | StdTrait::Try
                | StdTrait::FromResidual
                | StdTrait::Residual
                | StdTrait::Fn
                | StdTrait::FnMut
                | StdTrait::FnOnce
                | StdTrait::Destruct
                | StdTrait::Send
                | StdTrait::Sync
                | StdTrait::UnwindSafe
                | StdTrait::RefUnwindSafe
                | StdTrait::Unpin
                | StdTrait::Any
                | StdTrait::ConstParamTy
                | StdTrait::DerefPure
                | StdTrait::View(_)
                | StdTrait::ToString
                | StdTrait::ToOwned
                | StdTrait::DoubleEndedIterator
                | StdTrait::ExactSizeIterator
                | StdTrait::Sum
                | StdTrait::Product
                | StdTrait::Extend
                | StdTrait::RangeBounds
                | StdTrait::AtomicPrimitive
                | StdTrait::Termination
                | StdTrait::Wake
                | StdTrait::LocalWake
                | StdTrait::Descriptor(_)
                | StdTrait::SliceIndex => return None,
            };
            // `IntoStringError`'s source keeps the layout of the `Utf8Error` it is, which the proof
            // carries.
            let arguments = if trait_id == StdTrait::Error && is(own, CStrType::IntoStringError) {
                let Some(kind) = proof
                    .layouts
                    .and_then(|site| self.handed_layout_kind(site, span))
                else {
                    self.error(
                        span,
                        "rydshift: an impl of `Error` of an `IntoStringError` without the layout of its source",
                    );
                    return Some(None);
                };
                vec![kind]
            } else {
                Vec::new()
            };
            return Some(Some(error.ty(Vec::new()).member(name, arguments)));
        }
        let peeled = own.peel_references();
        match trait_id {
            StdTrait::Fmt(FmtTrait::Debug) if c_str_type(own).is_some() => named("Debug"),
            StdTrait::Fmt(FmtTrait::Display) if is(peeled, CStrType::Display) => named("Display"),
            StdTrait::Clone if is(peeled, CStrType::CString) => named("Clone"),
            StdTrait::Clone if holds(peeled, StdType::Box) => named("BoxClone"),
            StdTrait::PartialEq => {
                let (own_side, other_side) = (side(own)?, side(argument?)?);
                Some(Some(CText::CStrs.ty(Vec::new()).member(
                    "PartialEq",
                    vec![
                        runtime_type(own_side, Vec::new()),
                        runtime_type(other_side, Vec::new()),
                    ],
                )))
            }
            StdTrait::PartialOrd if text(own) && argument.is_some_and(text) => named("PartialOrd"),
            StdTrait::Ord if text(own) => named("Ord"),
            StdTrait::Hash if text(own) => named("Hash"),
            StdTrait::Default if is(own, CStrType::CString) || lent(own) => named("Default"),
            StdTrait::Default if holds(own, StdType::Box) => named("BoxDefault"),
            StdTrait::Default if holds(own, StdType::Rc) => named("RcDefault"),
            StdTrait::FromStr if is(own, CStrType::CString) => named("FromStr"),
            StdTrait::ToOwned if is(own, CStrType::CStr) => named("ToOwned"),
            StdTrait::Index if is(peeled, CStrType::CString) => named("Index"),
            StdTrait::Index if is(peeled, CStrType::CStr) => named("IndexFrom"),
            // What a `CString` dereferences to and is viewed as is the same bytes.
            StdTrait::Deref if is(peeled, CStrType::CString) => self.same_bytes(),
            StdTrait::View(ViewTrait::AsRef | ViewTrait::Borrow)
                if text(own) && argument.is_some_and(|target| is(target, CStrType::CStr)) =>
            {
                self.same_bytes()
            }
            // What is made of a C string's buffer lies where it did, where the crate reads where.
            StdTrait::From => c_str_from(own, argument?).map(|name| {
                let kept = name == "IntoVec" && self.places_viewed_text();
                named(if kept { "PlacedIntoVec" } else { name }).flatten()
            }),
            StdTrait::TryFrom
                if matches!(own, Type::Std(StdType::String, _))
                    && argument.is_some_and(|source| is(source, CStrType::CString)) =>
            {
                named(if self.places_viewed_text() {
                    "PlacedIntoString"
                } else {
                    "IntoString"
                })
            }
            StdTrait::Fmt(_)
            | StdTrait::Clone
            | StdTrait::Copy
            | StdTrait::Eq
            | StdTrait::PartialOrd
            | StdTrait::Ord
            | StdTrait::Hash
            | StdTrait::Hasher
            | StdTrait::FmtWrite
            | StdTrait::IoWrite
            | StdTrait::IoRead
            | StdTrait::BufRead
            | StdTrait::Seek
            | StdTrait::BuildHasher
            | StdTrait::Default
            | StdTrait::StructuralPartialEq
            | StdTrait::TrivialClone
            | StdTrait::Iterator
            | StdTrait::Freeze
            | StdTrait::Tuple
            | StdTrait::FusedIterator
            | StdTrait::TrustedLen
            | StdTrait::Sized
            | StdTrait::MetaSized
            | StdTrait::Binary(_)
            | StdTrait::Assign(_)
            | StdTrait::Unary(_)
            | StdTrait::Deref
            | StdTrait::DerefMut
            | StdTrait::Index
            | StdTrait::IndexMut
            | StdTrait::FromStr
            | StdTrait::TryFrom
            | StdTrait::Into
            | StdTrait::TryInto
            | StdTrait::IntoIterator
            | StdTrait::FromIterator
            | StdTrait::Drop
            | StdTrait::Future
            | StdTrait::Try
            | StdTrait::FromResidual
            | StdTrait::Residual
            | StdTrait::Fn
            | StdTrait::FnMut
            | StdTrait::FnOnce
            | StdTrait::Error
            | StdTrait::Destruct
            | StdTrait::Send
            | StdTrait::Sync
            | StdTrait::UnwindSafe
            | StdTrait::RefUnwindSafe
            | StdTrait::Unpin
            | StdTrait::Any
            | StdTrait::ConstParamTy
            | StdTrait::DerefPure
            | StdTrait::View(_)
            | StdTrait::ToString
            | StdTrait::ToOwned
            | StdTrait::DoubleEndedIterator
            | StdTrait::ExactSizeIterator
            | StdTrait::Sum
            | StdTrait::Product
            | StdTrait::Extend
            | StdTrait::RangeBounds
            | StdTrait::AtomicPrimitive
            | StdTrait::Termination
            | StdTrait::Wake
            | StdTrait::LocalWake
            | StdTrait::Descriptor(_)
            | StdTrait::SliceIndex => None,
        }
    }

    /// The runtime's witness of a view that is the value itself: Swift holds a `CString` and the
    /// `CStr` it views as the same bytes.
    fn same_bytes(&self) -> Option<Option<SwiftType>> {
        let bytes = Runtime::Vec.ty(vec![crate::types::integer(IntType::U8)]);
        Some(Some(runtime_type(Runtime::Itself, vec![bytes])))
    }
}

/// The runtime's witness, of `CStrs`, of the standard library's `From` of `source` for `target`,
/// where one of them is a C string.
fn c_str_from(target: &Type, source: &Type) -> Option<&'static str> {
    let borrowed =
        |ty: &Type| matches!(ty, Type::Reference { pointee, .. } if is(pointee, CStrType::CStr));
    let owned = |ty: &Type| is(ty, CStrType::CString);
    let non_zero_bytes = matches!(source, Type::Std(StdType::Vec, held)
        if matches!(held.first(), Some(Type::Std(StdType::NonZero, integer))
            if integer.first() == Some(&Type::Int(IntType::U8))));
    if owned(target) {
        return if borrowed(source) {
            Some("FromBorrowed")
        } else if holds(source, StdType::Cow) {
            Some("FromCow")
        } else if holds(source, StdType::Box) {
            Some("FromBoxed")
        } else if non_zero_bytes {
            Some("FromNonZero")
        } else {
            None
        };
    }
    if matches!(target, Type::Std(StdType::Vec, _)) && owned(source) {
        return Some("IntoVec");
    }
    if holds(target, StdType::Box) {
        return if borrowed(source) {
            Some("Boxed")
        } else if holds(source, StdType::Cow) {
            Some("BoxedCow")
        } else if owned(source) {
            Some("IntoBoxed")
        } else {
            None
        };
    }
    if holds(target, StdType::Cow) {
        let lent_string = matches!(source, Type::Reference { pointee, .. } if owned(pointee));
        return if owned(source) {
            Some("CowOwned")
        } else if borrowed(source) || lent_string {
            Some("CowBorrowed")
        } else {
            None
        };
    }
    if holds(target, StdType::Rc) && (owned(source) || borrowed(source)) {
        return Some("Shared");
    }
    None
}
