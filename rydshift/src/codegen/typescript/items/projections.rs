//! Associated projections appearing in function signatures.

use std::collections::HashMap;

use super::super::TsCodegen;
use super::super::calls::records::members::runtime_bound;
use super::super::names::Positional;
use super::substitutions::substitute_trait_ref;
use crate::ir::call::TraitId;
use crate::ir::generics::{Generics, TraitRef};
use crate::ir::std_item::StdTrait;
use crate::ir::std_item::traits::place_projection;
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

/// What is bound of the associated types where a member of an impl's record is written: the
/// equalities around it, and the type parameters named for the rest.
pub(super) struct BoundProjections {
    values: HashMap<Type, Type>,
    names: HashMap<Type, String>,
}

impl TsCodegen<'_, '_> {
    /// Binds the associated types the signature of a method with generics of its own mentions,
    /// for its member of an impl's record: each equality it declares, and a type parameter for
    /// each other projection of its own type parameters, named after those already bound. Gives
    /// what was bound before, and the names the member declares as its own.
    pub(super) fn bind_own_projections<'t>(
        &self,
        own: &Generics,
        signature: impl IntoIterator<Item = &'t Type>,
    ) -> (BoundProjections, Vec<String>) {
        let before = BoundProjections {
            values: self.projections.borrow().clone(),
            names: self.projection_names.borrow().clone(),
        };
        self.projections.borrow_mut().extend(
            own.projections
                .iter()
                .map(|equality| (equality.projection.clone(), equality.value.clone())),
        );
        let mut unresolved = Vec::new();
        for ty in signature {
            collect_projections(ty, &mut unresolved);
        }
        unresolved.extend(self.bound_projections(None, own));
        // A projection of the method's own type parameters is its own, whatever is bound around
        // it; any other is bound there.
        unresolved.retain(|projection| {
            let mut mentioned = Vec::new();
            projection.collect_parameters(&mut mentioned);
            !self.projections.borrow().contains_key(projection)
                && mentioned
                    .iter()
                    .any(|parameter| own.params.iter().any(|param| param.id == *parameter))
        });
        unresolved.sort_by_key(|projection| format!("{projection:?}"));
        unresolved.dedup();
        let offset = self.projection_names.borrow().len();
        let names: Vec<String> = (0..unresolved.len())
            .map(|index| Positional::Associated.name(offset.saturating_add(index)))
            .collect();
        self.projection_names
            .borrow_mut()
            .extend(unresolved.into_iter().zip(names.iter().cloned()));
        (before, names)
    }

    /// The associated types a function's signature names that no equality of its generics or
    /// of those around it binds, in the order the function declares a type parameter for each.
    pub(super) fn unresolved_projections<'t>(
        &self,
        parent: Option<&Generics>,
        own: &Generics,
        signature: impl IntoIterator<Item = &'t Type>,
    ) -> Vec<Type> {
        let bound: Vec<&Type> = parent
            .into_iter()
            .flat_map(|generics| &generics.projections)
            .chain(&own.projections)
            .map(|equality| &equality.projection)
            .collect();
        let mut unresolved = Vec::new();
        for ty in signature {
            collect_projections(ty, &mut unresolved);
        }
        unresolved.extend(self.bound_projections(parent, own));
        unresolved.retain(|projection| !bound.contains(&projection));
        unresolved.sort_by_key(|projection| format!("{projection:?}"));
        unresolved.dedup();
        unresolved
    }

    /// Restores what was bound before `bind_own_projections`.
    pub(super) fn restore_projections(&self, before: BoundProjections) {
        *self.projections.borrow_mut() = before.values;
        *self.projection_names.borrow_mut() = before.names;
    }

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
        } else if bound.trait_id == TraitId::Std(StdTrait::ToOwned) {
            returned(StdAssociatedType::Owned)
        } else if matches!(
            bound.trait_id,
            TraitId::Std(StdTrait::TryFrom | StdTrait::TryInto)
        ) {
            returned(StdAssociatedType::Error)
        } else if let Some(borrowed) = place_projection(bound) {
            // What the method borrows is named by the supertrait that declares it.
            return vec![borrowed];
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
