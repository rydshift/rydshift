//! Associated projections appearing in function signatures.

use super::super::TsCodegen;
use super::super::calls::records::members::runtime_bound;
use super::substitutions::substitute_trait_ref;
use crate::ir::call::TraitId;
use crate::ir::generics::{Generics, TraitRef};
use crate::ir::std_item::StdTrait;
use crate::ir::types::{AssociatedTypeId, HostType, StdAssociatedType, Type};

/// How far a dictionary's type is followed through the bounds a trait declares on its
/// associated types. A trait whose associated type is bound by the trait itself never ends.
const NESTED_BOUNDS: usize = 4;

pub(super) fn collect_projections(ty: &Type, output: &mut Vec<Type>) {
    match ty {
        Type::Projection { trait_ref, .. } => {
            output.push(ty.clone());
            collect_projections(&trait_ref.self_ty, output);
            for argument in &trait_ref.arguments {
                collect_projections(argument, output);
            }
        }
        Type::Reference { pointee, .. } | Type::Slice(pointee) => {
            collect_projections(pointee, output);
        }
        Type::Tuple(fields) | Type::Adt(_, fields) | Type::Std(_, fields) => {
            for field in fields {
                collect_projections(field, output);
            }
        }
        Type::Array { element, .. } => collect_projections(element, output),
        Type::Function {
            params,
            output: result,
            ..
        } => {
            for param in params {
                collect_projections(param, output);
            }
            collect_projections(result, output);
        }
        Type::Host(HostType::Runtime { arguments, .. }) => {
            for argument in arguments {
                collect_projections(argument, output);
            }
        }
        Type::Unit
        | Type::Never
        | Type::Bool
        | Type::Char
        | Type::Str
        | Type::Int(_)
        | Type::Float(_)
        | Type::TraitObject(_)
        | Type::Host(_)
        | Type::Parameter(_) => {}
    }
}

impl TsCodegen<'_, '_> {
    /// The associated types the dictionary of `bound` is written with: every one of a trait
    /// of this crate, and the one a standard trait's methods return.
    pub(in crate::codegen::typescript) fn dictionary_projections(
        &self,
        bound: &TraitRef,
    ) -> Vec<Type> {
        let returned = |associated: StdAssociatedType| vec![AssociatedTypeId::Std(associated)];
        let associated: Vec<AssociatedTypeId> = if let TraitId::User(_) = bound.trait_id {
            self.index
                .user_trait(bound.trait_id)
                .map(|declaration| {
                    declaration
                        .associated_types
                        .iter()
                        .map(|associated| associated.id.clone())
                        .collect()
                })
                .unwrap_or_default()
        } else if matches!(
            bound.trait_id,
            TraitId::Std(
                StdTrait::Binary(_) | StdTrait::Unary(_) | StdTrait::Index | StdTrait::Future
            )
        ) {
            returned(StdAssociatedType::Output)
        } else if bound.trait_id == TraitId::Std(StdTrait::Iterator) {
            returned(StdAssociatedType::Item)
        } else if bound.trait_id == TraitId::Std(StdTrait::IntoIterator) {
            vec![
                AssociatedTypeId::Std(StdAssociatedType::Item),
                AssociatedTypeId::Std(StdAssociatedType::IntoIter),
            ]
        } else if bound.trait_id == TraitId::Std(StdTrait::FromStr) {
            returned(StdAssociatedType::Err)
        } else {
            Vec::new()
        };
        associated
            .into_iter()
            .map(|associated| Type::Projection {
                trait_ref: Box::new(bound.clone()),
                associated,
            })
            .collect()
    }

    /// The associated types the signature of a function with these bounds mentions through
    /// its dictionaries, beside the ones its own types name.
    pub(in crate::codegen::typescript) fn bound_projections(
        &self,
        parent: Option<&Generics>,
        own: &Generics,
    ) -> Vec<Type> {
        let mut found = Vec::new();
        for bound in parent
            .into_iter()
            .flat_map(|generics| &generics.bounds)
            .chain(&own.bounds)
            .filter(|bound| runtime_bound(bound.trait_id))
        {
            self.collect_dictionary_projections(bound, &mut found, NESTED_BOUNDS);
        }
        found
    }

    /// The associated types the dictionary of `bound` is written with, and those of the
    /// records it keeps for the bounds its trait declares on its associated types.
    fn collect_dictionary_projections(
        &self,
        bound: &TraitRef,
        found: &mut Vec<Type>,
        depth: usize,
    ) {
        collect_projections(&bound.self_ty, found);
        for argument in &bound.arguments {
            collect_projections(argument, found);
        }
        found.extend(self.dictionary_projections(bound));
        let (Some(declaration), Some(deeper)) =
            (self.index.user_trait(bound.trait_id), depth.checked_sub(1))
        else {
            return;
        };
        for associated in &declaration.associated_types {
            for associated_bound in &associated.bounds {
                if runtime_bound(associated_bound.trait_id) {
                    let selected = substitute_trait_ref(associated_bound, declaration, bound);
                    self.collect_dictionary_projections(&selected, found, deeper);
                }
            }
        }
    }
}
