//! Associated types selected by standard impls whose concrete self type identifies what they
//! give. The witness selection supports the same shapes.

use rydshift_ir::call::{Proof, TraitId};
use rydshift_ir::std_item::{StdTrait, StdType};
use rydshift_ir::types::{StdAssociatedType, Type};

use crate::SwiftCodegen;

impl SwiftCodegen<'_> {
    /// What a standard proof gives where its self type identifies the associated type.
    pub(super) fn standard_given_type(
        &self,
        proof: &Proof,
        associated: StdAssociatedType,
    ) -> Option<Type> {
        if matches!(
            proof.trait_ref.trait_id,
            TraitId::Std(StdTrait::Deref | StdTrait::DerefMut)
        ) && associated == StdAssociatedType::Target
        {
            return deref_target(&proof.trait_ref.self_ty);
        }
        if proof.trait_ref.trait_id == TraitId::Std(StdTrait::ToOwned)
            && associated == StdAssociatedType::Owned
        {
            return owned_type(proof);
        }
        if matches!(
            proof.trait_ref.trait_id,
            TraitId::Std(StdTrait::Index | StdTrait::IndexMut)
        ) && associated == StdAssociatedType::Output
        {
            return indexed_type(&proof.trait_ref.self_ty);
        }
        if proof.trait_ref.trait_id == TraitId::Std(StdTrait::BuildHasher)
            && associated == StdAssociatedType::Hasher
        {
            return hasher_type(&proof.trait_ref.self_ty);
        }
        None
    }
}

/// The target of a standard `Deref` impl the Swift witness path supports.
fn deref_target(ty: &Type) -> Option<Type> {
    match ty {
        Type::Reference { pointee, .. } => Some((**pointee).clone()),
        Type::Std(StdType::Vec, arguments) => arguments
            .first()
            .map(|element| Type::Slice(Box::new(element.clone()))),
        Type::Std(StdType::String, _) => Some(Type::Str),
        Type::Std(StdType::Box | StdType::Rc | StdType::AssertUnwindSafe, arguments) => {
            arguments.first().cloned()
        }
        Type::Unit
        | Type::Never
        | Type::Bool
        | Type::Char
        | Type::Str
        | Type::Int(_)
        | Type::Float(_)
        | Type::Parameter(_)
        | Type::Projection { .. }
        | Type::Tuple(_)
        | Type::Array { .. }
        | Type::Slice(_)
        | Type::Function { .. }
        | Type::TraitObject(_)
        | Type::Adt(..)
        | Type::Std(..)
        | Type::Host(_) => None,
    }
}

/// What a standard `ToOwned` impl owns: text and slices have their collection types, while the
/// blanket impl owns another value of its cloned self type.
fn owned_type(proof: &Proof) -> Option<Type> {
    match &proof.trait_ref.self_ty {
        Type::Str => Some(Type::Std(StdType::String, Vec::new())),
        Type::Slice(element) => Some(Type::Std(StdType::Vec, vec![(**element).clone()])),
        self_ty
            if proof.nested.iter().any(|nested| {
                nested.trait_ref.trait_id == TraitId::Std(StdTrait::Clone)
                    && nested.trait_ref.self_ty == *self_ty
            }) =>
        {
            Some(self_ty.clone())
        }
        Type::Unit
        | Type::Never
        | Type::Bool
        | Type::Char
        | Type::Int(_)
        | Type::Float(_)
        | Type::Parameter(_)
        | Type::Projection { .. }
        | Type::Reference { .. }
        | Type::Tuple(_)
        | Type::Array { .. }
        | Type::Function { .. }
        | Type::TraitObject(_)
        | Type::Adt(..)
        | Type::Std(..)
        | Type::Host(_) => None,
    }
}

/// The element a supported standard `Index` impl lends.
fn indexed_type(ty: &Type) -> Option<Type> {
    match ty {
        Type::Std(StdType::Vec | StdType::VecDeque, arguments) => arguments.first().cloned(),
        Type::Array { element, .. } | Type::Slice(element) => Some((**element).clone()),
        Type::Unit
        | Type::Never
        | Type::Bool
        | Type::Char
        | Type::Str
        | Type::Int(_)
        | Type::Float(_)
        | Type::Parameter(_)
        | Type::Projection { .. }
        | Type::Reference { .. }
        | Type::Tuple(_)
        | Type::Function { .. }
        | Type::TraitObject(_)
        | Type::Adt(..)
        | Type::Std(..)
        | Type::Host(_) => None,
    }
}

/// The hasher a supported standard `BuildHasher` impl makes.
fn hasher_type(ty: &Type) -> Option<Type> {
    match ty {
        Type::Std(StdType::RandomState, _) => Some(Type::Std(StdType::DefaultHasher, Vec::new())),
        Type::Std(StdType::BuildHasherDefault, arguments) => arguments.first().cloned(),
        Type::Unit
        | Type::Never
        | Type::Bool
        | Type::Char
        | Type::Str
        | Type::Int(_)
        | Type::Float(_)
        | Type::Parameter(_)
        | Type::Projection { .. }
        | Type::Reference { .. }
        | Type::Tuple(_)
        | Type::Array { .. }
        | Type::Slice(_)
        | Type::Function { .. }
        | Type::TraitObject(_)
        | Type::Adt(..)
        | Type::Std(..)
        | Type::Host(_) => None,
    }
}
