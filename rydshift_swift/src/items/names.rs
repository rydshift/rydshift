//! How an item of a trait is named, and whether a requirement of the runtime's takes its caller's
//! location.

use rydshift_ir::call::TraitId;
use rydshift_ir::operator::{BinaryOp, UnaryOp};
use rydshift_ir::std_item::StdTrait;

/// The name a trait's protocol declares the default `name` under where it is handed layouts,
/// which the impls that take it hand it from their records.
pub(crate) fn laid_default(name: &str) -> String {
    format!("_laid_{name}")
}

/// The name of the member a trait object's entry calls for the method `name`, which only some
/// impl tracks: Rust's shim, which hands no location.
pub(crate) fn shim_name(name: &str) -> String {
    format!("_shim_{name}")
}

/// The name of a method of an impl as its witness declares it: a method of a trait of the standard
/// library's as the runtime's protocol names it (`partial_cmp` as `partialCmp`), and any other as
/// it is.
pub(crate) fn method_name(name: &str, trait_id: TraitId) -> String {
    match trait_id {
        TraitId::Std(_) => camel_case(name),
        TraitId::User(_) => name.to_owned(),
    }
}

/// The member of the runtime's protocol that gives the place of the part the method `member` lends,
/// which generic code calls.
pub(crate) fn lent_name(member: &str) -> String {
    format!("{member}Lent")
}

/// The member of an impl's witness that gives the place of the part the method `member` lends.
pub(super) fn placed_name(member: &str) -> String {
    format!("{member}Placed")
}

fn camel_case(name: &str) -> String {
    let mut parts = name.split('_');
    let mut camel = parts.next().unwrap_or_default().to_owned();
    for part in parts {
        let mut characters = part.chars();
        if let Some(first) = characters.next() {
            camel.extend(first.to_uppercase());
            camel.push_str(characters.as_str());
        }
    }
    camel
}

/// Whether the runtime protocol always hands this standard trait method a caller location.
pub(crate) fn tracked_requirement(trait_id: TraitId, method: &str) -> bool {
    match trait_id {
        TraitId::Std(StdTrait::Clone) => matches!(method, "clone" | "clone_from"),
        TraitId::Std(StdTrait::FromIterator) => method == "from_iter",
        TraitId::Std(StdTrait::Sum) => method == "sum",
        TraitId::Std(StdTrait::Product) => method == "product",
        TraitId::Std(StdTrait::Extend) => {
            matches!(method, "extend" | "extend_one" | "extend_reserve")
        }
        TraitId::Std(StdTrait::PartialEq) => method == "eq",
        TraitId::Std(StdTrait::PartialOrd) => {
            matches!(method, "partial_cmp" | "lt" | "le" | "gt" | "ge")
        }
        TraitId::Std(StdTrait::Ord) => method == "clamp",
        TraitId::Std(StdTrait::Binary(
            BinaryOp::Add
            | BinaryOp::Sub
            | BinaryOp::Mul
            | BinaryOp::Div
            | BinaryOp::Rem
            | BinaryOp::Shl
            | BinaryOp::Shr,
        ))
        | TraitId::Std(StdTrait::Assign(
            BinaryOp::Add
            | BinaryOp::Sub
            | BinaryOp::Mul
            | BinaryOp::Div
            | BinaryOp::Rem
            | BinaryOp::Shl
            | BinaryOp::Shr,
        ))
        | TraitId::Std(StdTrait::Unary(UnaryOp::Neg))
        | TraitId::Std(StdTrait::Index | StdTrait::IndexMut) => true,
        TraitId::Std(StdTrait::SliceIndex) => matches!(method, "index" | "index_mut"),
        TraitId::Std(
            StdTrait::Fmt(_)
            | StdTrait::Copy
            | StdTrait::Eq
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
            | StdTrait::From
            | StdTrait::FromStr
            | StdTrait::TryFrom
            | StdTrait::Into
            | StdTrait::TryInto
            | StdTrait::IntoIterator
            | StdTrait::Drop
            | StdTrait::Try
            | StdTrait::FromResidual
            | StdTrait::Residual
            | StdTrait::Future
            | StdTrait::Fn
            | StdTrait::FnMut
            | StdTrait::FnOnce
            | StdTrait::Error
            | StdTrait::Destruct
            | StdTrait::Send
            | StdTrait::UnwindSafe
            | StdTrait::RefUnwindSafe
            | StdTrait::Sync
            | StdTrait::Unpin
            | StdTrait::Any
            | StdTrait::ConstParamTy
            | StdTrait::DerefPure
            | StdTrait::View(_)
            | StdTrait::ToString
            | StdTrait::ToOwned
            | StdTrait::DoubleEndedIterator
            | StdTrait::ExactSizeIterator
            | StdTrait::RangeBounds
            | StdTrait::AtomicPrimitive
            | StdTrait::Termination
            | StdTrait::Wake
            | StdTrait::LocalWake
            | StdTrait::Descriptor(_),
        )
        | TraitId::User(_) => false,
    }
}
