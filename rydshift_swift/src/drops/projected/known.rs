//! What a projection of what a bound by the standard library gives is, where the code's bounds
//! pin it or the type the bound is of says: an iterator or a future of the runtime's, an
//! associated type of the crate's whose bound fixes it, or a type with an impl of the crate's.

use rydshift_ir::call::TraitId;
use rydshift_ir::generics::{GenericArgument, GenericParam, TraitRef};
use rydshift_ir::std_item::{StdTrait, StdType};
use rydshift_ir::types::folded::{Folded, folded};
use rydshift_ir::types::tried::standard_projection;
use rydshift_ir::types::{AssociatedTypeId, StdAssociatedType, Type, Tys};

use super::given;
use crate::SwiftCodegen;
use crate::types::iterators::yielded;
use crate::types::runtime_future_output;
use crate::types::substituted::substituted_arguments;

impl SwiftCodegen<'_> {
    /// What `projected`, a projection of what a bound by the standard library gives, is where the
    /// type the bound is of is known: the resolver leaves one of the runtime's future or iterator,
    /// or of a type with an impl of the crate's, written as the projection.
    pub(crate) fn known_projection(&self, projected: &Type) -> Option<Type> {
        // One the code's bounds pin to a type is that type.
        if let Some(equality) = self
            .pinned
            .borrow()
            .iter()
            .find(|equality| equality.projection == *projected)
        {
            return Some(equality.value.clone());
        }
        // An iterable's iterator yields its items, as `IntoIterator` declares of it.
        if let Type::Projection {
            trait_ref,
            associated: AssociatedTypeId::Std(StdAssociatedType::Item),
        } = projected
            && trait_ref.trait_id == TraitId::Std(StdTrait::Iterator)
            && let Type::Projection {
                trait_ref: iterable,
                associated: AssociatedTypeId::Std(StdAssociatedType::IntoIter),
            } = &trait_ref.self_ty
            && iterable.trait_id == TraitId::Std(StdTrait::IntoIterator)
        {
            return Some(Type::Projection {
                trait_ref: iterable.clone(),
                associated: AssociatedTypeId::Std(StdAssociatedType::Item),
            });
        }
        let Type::Projection {
            trait_ref,
            associated: AssociatedTypeId::Std(associated),
        } = projected
        else {
            return None;
        };
        if !given(trait_ref.trait_id).contains(associated) {
            return None;
        }
        if let Some(standard) = standard_projection(trait_ref, &AssociatedTypeId::Std(*associated))
        {
            return Some(standard);
        }
        // What stops the flow of a short-circuiting fold being written is its result parameter,
        // which names the stop.
        if let Some((result, _)) = self.try_fold.borrow().as_ref()
            && let Some(Folded::Residual) = folded(projected, result)
        {
            return Some(Type::Parameter(result.clone()));
        }
        // An iterator of the runtime's is what its `into_iter` makes, and gives what it does.
        let known = match associated {
            StdAssociatedType::Output if trait_ref.trait_id == TraitId::Std(StdTrait::Future) => {
                runtime_future_output(&trait_ref.self_ty).cloned()
            }
            StdAssociatedType::Item => {
                yielded(&trait_ref.self_ty).or_else(|| object_item(&trait_ref.self_ty))
            }
            StdAssociatedType::IntoIter => yielded(&trait_ref.self_ty)
                .is_some()
                .then(|| trait_ref.self_ty.clone()),
            StdAssociatedType::Hasher
                if trait_ref.trait_id == TraitId::Std(StdTrait::BuildHasher) =>
            {
                match &trait_ref.self_ty {
                    Type::Std(StdType::RandomState, _) => {
                        Some(Type::Std(StdType::DefaultHasher, Tys::new(Vec::new())))
                    }
                    Type::Std(StdType::BuildHasherDefault, arguments) => arguments.first().cloned(),
                    Type::Unit
                    | Type::Never
                    | Type::Bool
                    | Type::Char
                    | Type::Str
                    | Type::Int(_)
                    | Type::Float(_)
                    | Type::Reference { .. }
                    | Type::RawPointer { .. }
                    | Type::Slice(_)
                    | Type::Array { .. }
                    | Type::Tuple(_)
                    | Type::Adt(..)
                    | Type::Std(_, _)
                    | Type::Parameter(_)
                    | Type::Projection { .. }
                    | Type::Function { .. }
                    | Type::TraitObject(_)
                    | Type::Host(_) => None,
                }
            }
            StdAssociatedType::Content
            | StdAssociatedType::Target
            | StdAssociatedType::Err
            | StdAssociatedType::Error
            | StdAssociatedType::Residual
            | StdAssociatedType::TryType
            | StdAssociatedType::Owned => None,
            StdAssociatedType::Output | StdAssociatedType::Hasher => None,
        };
        known
            .or_else(|| self.declared_projection(projected, trait_ref))
            .or_else(|| {
                self.context
                    .index
                    .impl_of(trait_ref.trait_id, &trait_ref.self_ty)?
                    .associated_types
                    .iter()
                    .find(|value| value.id == AssociatedTypeId::Std(*associated))
                    .map(|value| value.ty.clone())
            })
    }

    /// What `projected`, of `trait_ref`, is where the type it is of is an associated type of the
    /// crate's whose bound fixes it: `u8` of `<S::Bytes as Iterator>::Item` for
    /// `type Bytes: Iterator<Item = u8>`.
    fn declared_projection(&self, projected: &Type, trait_ref: &TraitRef) -> Option<Type> {
        let Type::Projection {
            trait_ref: owner,
            associated: associated @ AssociatedTypeId::User(_),
        } = &trait_ref.self_ty
        else {
            return None;
        };
        let TraitId::User(symbol) = owner.trait_id else {
            return None;
        };
        let trait_item = self.context.index.trait_item(symbol)?;
        let declaration = trait_item
            .associated_types
            .iter()
            .find(|declaration| declaration.id == *associated)?;
        // Its bounds are written of the trait's own parameters, `Self` first, and of its own,
        // which the projection's arguments give after the trait's.
        let arguments: Vec<GenericArgument> =
            std::iter::once(GenericArgument::Type(owner.self_ty.clone()))
                .chain(owner.arguments.iter().cloned())
                .collect();
        let params: Vec<GenericParam> = trait_item
            .generics
            .params
            .iter()
            .chain(&declaration.own_params)
            .cloned()
            .collect();
        declaration
            .projections
            .iter()
            .find(|equality| {
                substituted_arguments(&equality.projection, &params, &arguments) == *projected
            })
            .map(|equality| substituted_arguments(&equality.value, &params, &arguments))
    }
}

/// What a trait object of the crate's whose trait has an iterator supertrait yields, which its
/// type fixes, behind a box or a `&mut`, which step it as Rust's impls for them do.
fn object_item(ty: &Type) -> Option<Type> {
    match ty {
        Type::Reference {
            mutable: true,
            pointee,
        } => yielded(pointee).or_else(|| object_item(pointee)),
        Type::Std(StdType::Box, held) => {
            let inner = held.first()?;
            yielded(inner).or_else(|| object_item(inner))
        }
        Type::TraitObject(object) => object
            .associated
            .iter()
            .find(|(id, _)| *id == AssociatedTypeId::Std(StdAssociatedType::Item))
            .map(|(_, item)| item.clone()),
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
        | Type::Adt(..)
        | Type::Std(..)
        | Type::Parameter(_)
        | Type::Projection { .. }
        | Type::Host(_) => None,
    }
}
