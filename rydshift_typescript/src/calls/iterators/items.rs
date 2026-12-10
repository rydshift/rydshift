//! The item an iterator that is no standard iterator yields.

use super::super::super::TsCodegen;
use rydshift_ir::call::{Proof, TraitId};
use rydshift_ir::std_item::StdTrait;
use rydshift_ir::types::{AssociatedTypeId, StdAssociatedType, Type};

impl<'a> TsCodegen<'_, 'a> {
    /// What the iterator `impls` proves `Iterator` of yields, where it is no standard iterator:
    /// the bound's `Item` of one generic code holds, and the `Item` the impl of one of the
    /// crate's names.
    pub(crate) fn iterated_item(&self, impls: &[Proof]) -> Option<Type> {
        let bound = impls
            .iter()
            .find(|bound| bound.trait_ref.trait_id == TraitId::Std(StdTrait::Iterator))?;
        match bound.trait_ref.self_ty.peel_references() {
            Type::Parameter(_) | Type::Projection { .. } => Some(Type::Projection {
                trait_ref: Box::new(bound.trait_ref.clone()),
                associated: AssociatedTypeId::Std(StdAssociatedType::Item),
            }),
            Type::Adt(symbol, _, _) => self
                .index
                .implementation(bound.trait_ref.trait_id, *symbol)?
                .associated_types
                .iter()
                .find(|associated| associated.id == AssociatedTypeId::Std(StdAssociatedType::Item))
                .map(|associated| associated.ty.clone()),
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
            | Type::Host(_)
            | Type::Std(_, _) => None,
        }
    }
}
