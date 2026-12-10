//! The witnesses of the standard library's impls of the traits that borrow one type as another:
//! `AsRef`, `Borrow` and `Deref`, which Swift holds as the value reached, and `AsMut` and
//! `BorrowMut`, which lend a place of it. A shared reference is the value it refers to, so its
//! impls that forward to what it refers to are that value's.
//!
//! This module tells what a type of the standard library's is viewed as, and gives the proof of
//! the byte slice vectored io views. `borrowed` holds the witnesses of `AsRef`, `Borrow`, `AsMut`
//! and `BorrowMut`, and `deref` those of `Deref`.

use rydshift_ir::call::{Proof, TraitId};
use rydshift_ir::generics::TraitRef;
use rydshift_ir::std_item::StdType;
use rydshift_ir::types::{IntType, Ty, Type};

use crate::runtime::Runtime;

mod borrowed;
mod deref;

/// What a type of the standard library's is viewed as by its own impls.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Viewed {
    /// A vector's or an array's elements, as a slice.
    Elements,
    /// A string's text, as a `str`.
    Text,
    /// A string's or a `str`'s bytes.
    Bytes,
    /// What a box or an `Rc` holds.
    Contents,
}

/// The runtime's namespace of the witnesses of `held` viewed as `target`, with the part of
/// `held` it is generic at, and what of it is viewed, where the standard library views it so.
fn viewed<'held>(
    held: &'held Type,
    target: &Type,
) -> Option<(Runtime, Option<&'held Type>, Viewed)> {
    let element_of = |element: &Type| Type::Slice(Ty::new(element.clone())) == *target;
    let bytes = Type::Slice(Ty::new(Type::Int(IntType::U8))) == *target;
    match held {
        Type::Std(StdType::Vec, arguments)
            if let Some(element) = arguments.first()
                && element_of(element) =>
        {
            Some((Runtime::Vec, Some(element), Viewed::Elements))
        }
        Type::Array { element, .. } if element_of(element) => {
            Some((Runtime::Arrays, Some(element), Viewed::Elements))
        }
        Type::Std(StdType::String, _) if *target == Type::Str => {
            Some((Runtime::RustString, None, Viewed::Text))
        }
        Type::Std(StdType::String, _) if bytes => Some((Runtime::RustString, None, Viewed::Bytes)),
        Type::Str if bytes => Some((Runtime::Str, None, Viewed::Bytes)),
        Type::Std(StdType::Box, arguments)
            if let Some(contents) = arguments.first()
                && contents == target =>
        {
            Some((Runtime::Box, Some(contents), Viewed::Contents))
        }
        Type::Std(StdType::Rc, arguments)
            if let Some(contents) = arguments.first()
                && contents == target =>
        {
            Some((Runtime::Rc, Some(contents), Viewed::Contents))
        }
        Type::Unit
        | Type::Never
        | Type::Bool
        | Type::Char
        | Type::Str
        | Type::Int(_)
        | Type::Float(_)
        | Type::Reference { .. }
        | Type::RawPointer { .. }
        | Type::Tuple(_)
        | Type::Array { .. }
        | Type::Slice(_)
        | Type::Function { .. }
        | Type::TraitObject(_)
        | Type::Adt(..)
        | Type::Std(..)
        | Type::Parameter(_)
        | Type::Projection { .. }
        | Type::Host(_) => None,
    }
}

/// The standard library's proof of `trait_id` for `&[u8]`, standing on its proofs for `[u8]` and
/// `u8`: what a buffer of vectored io's is, as the slice of bytes it views.
pub(super) fn viewed_bytes(trait_id: TraitId) -> Proof {
    let byte = Type::Int(IntType::U8);
    let proved = |self_ty: Type, nested: Vec<Proof>| {
        Proof::standard(
            TraitRef {
                trait_id,
                self_ty,
                arguments: Vec::new(),
            },
            nested,
        )
    };
    let element = proved(byte.clone(), Vec::new());
    let slice = proved(Type::Slice(Ty::new(byte.clone())), vec![element]);
    proved(
        Type::Reference {
            mutable: false,
            pointee: Ty::new(Type::Slice(Ty::new(byte))),
        },
        vec![slice],
    )
}
