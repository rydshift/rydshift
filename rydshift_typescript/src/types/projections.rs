//! An associated type as a TypeScript type: what the scope, the standard library or the
//! iterable it belongs to says it is, or the name the scope gives it.

use oxc_ast::ast::TSType;
use rydshift_ir::call::TraitId;
use rydshift_ir::std_item::{StdTrait, StdType};
use rydshift_ir::types::operated::primitive_operator_output;
use rydshift_ir::types::{AssociatedTypeId, StdAssociatedType, Type};

use super::super::TsCodegen;
use super::super::runtime::types::RuntimeType;
use super::held_as_runtime_hasher;

impl<'a> TsCodegen<'_, 'a> {
    /// The projection `ty`.
    pub(super) fn projection_type(&self, ty: &Type) -> TSType<'a> {
        let js = &self.js;
        // A projection of a standard trait a method's own bound introduces is the name the
        // records of its trait are generic over, whatever the scope or the standard library
        // knows of the type it is written at.
        if let Some(name) = self.bound_name(ty) {
            return self.named_projection(&name, ty);
        }
        match self.fixed_projection(ty) {
            Some(value) => self.compile_type(&value),
            None if held_as_runtime_hasher(ty) => self.runtime_type(RuntimeType::Hasher),
            // What the standard library's operator of a primitive gives is the primitive.
            None if let Type::Projection {
                trait_ref,
                associated,
            } = ty
                && let Some(operand) = primitive_operator_output(trait_ref, associated) =>
            {
                self.compile_type(&operand)
            }
            // What an iterator of the standard library's gives is what its type names.
            None if let Type::Projection {
                trait_ref,
                associated: AssociatedTypeId::Std(StdAssociatedType::Item),
            } = ty
                && matches!(
                    trait_ref.trait_id,
                    TraitId::Std(
                        StdTrait::Iterator
                            | StdTrait::DoubleEndedIterator
                            | StdTrait::ExactSizeIterator
                    )
                )
                && let Some(item) = trait_ref.self_ty.iterator_item() =>
            {
                self.compile_type(item)
            }
            // A future of the runtime's yields its first type argument.
            None if let Type::Projection {
                trait_ref,
                associated: AssociatedTypeId::Std(StdAssociatedType::Output),
            } = ty
                && trait_ref.trait_id == TraitId::Std(StdTrait::Future)
                && let Type::Std(StdType::Future, output) = trait_ref.self_ty.peel_references()
                && let Some(output) = output.first() =>
            {
                self.compile_type(output)
            }
            // A range of integers or characters yields what it ranges over.
            None if let Type::Projection {
                trait_ref,
                associated: AssociatedTypeId::Std(StdAssociatedType::Item),
            } = ty
                && matches!(
                    trait_ref.trait_id,
                    TraitId::Std(
                        StdTrait::Iterator
                            | StdTrait::DoubleEndedIterator
                            | StdTrait::ExactSizeIterator
                            | StdTrait::IntoIterator
                    )
                )
                && let Type::Std(
                    StdType::Range | StdType::RangeInclusive | StdType::RangeFrom,
                    ranged,
                ) = &trait_ref.self_ty
                && let Some(item) = ranged.first() =>
            {
                self.compile_type(item)
            }
            // What an iterable's iterator yields is the iterable's item, as `IntoIterator`
            // declares `IntoIter: Iterator<Item = Self::Item>`.
            None if let Type::Projection {
                trait_ref,
                associated: AssociatedTypeId::Std(StdAssociatedType::Item),
            } = ty
                && matches!(
                    trait_ref.trait_id,
                    TraitId::Std(
                        StdTrait::Iterator
                            | StdTrait::DoubleEndedIterator
                            | StdTrait::ExactSizeIterator
                    )
                )
                && let Type::Projection {
                    trait_ref: iterable,
                    associated: AssociatedTypeId::Std(StdAssociatedType::IntoIter),
                } = &trait_ref.self_ty
                && iterable.trait_id == TraitId::Std(StdTrait::IntoIterator) =>
            {
                self.compile_type(&Type::Projection {
                    trait_ref: iterable.clone(),
                    associated: AssociatedTypeId::Std(StdAssociatedType::Item),
                })
            }
            // What `into_iter` makes of an iterable of the standard library's, whose type the
            // projections it names that the scope knows may only show.
            None if let Type::Projection {
                trait_ref,
                associated:
                    AssociatedTypeId::Std(
                        made @ (StdAssociatedType::Item | StdAssociatedType::IntoIter),
                    ),
            } = ty
                && trait_ref.trait_id == TraitId::Std(StdTrait::IntoIterator)
                && let Some((item, iterator)) = self
                    .known_projections(&trait_ref.self_ty)
                    .made_into_iterator() =>
            {
                self.compile_type(if *made == StdAssociatedType::Item {
                    &item
                } else {
                    &iterator
                })
            }
            // A projection a type's declaration or glue declares a parameter for, as it is.
            None if let Some(name) = self.applied_names.borrow().get(ty).cloned() => {
                js.ty_ref(&name, Vec::new())
            }
            // A type generic over types of its own that an impl in scope gives a value.
            None if let Some(value) = self.family_value(ty) => self.compile_type(&value),
            // A projection at types that select an impl of the crate's, as that impl gives it.
            None if let Some(value) = self.selected_projection(ty) => self.compile_type(&value),
            // A projection the object of another's types holds, read from it.
            None if let Some(value) = self.projection_through_types(ty) => {
                self.type_value_type(&value)
            }
            None => {
                let name = self
                    .projection_names
                    .borrow()
                    .get(&self.projection_key(ty))
                    .cloned();
                name.map_or_else(|| js.ty_never(), |name| self.named_projection(&name, ty))
            }
        }
    }

    /// The name the scope gives `projection`, where it projects a type of a standard trait and
    /// a method's own bound introduces it.
    fn bound_name(&self, projection: &Type) -> Option<String> {
        let Type::Projection { trait_ref, .. } = projection else {
            return None;
        };
        if !matches!(trait_ref.trait_id, TraitId::Std(_)) {
            return None;
        }
        let key = self.projection_key(projection);
        if !self.bound_names.borrow().contains(&key) {
            return None;
        }
        self.projection_names.borrow().get(&key).cloned()
    }
}
