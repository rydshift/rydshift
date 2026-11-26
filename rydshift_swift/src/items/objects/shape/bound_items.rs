//! The associated types of the bounds a trait declares on its associated types that a method of
//! its vtable names, as `Listed<Self::Bag>` of `struct Listed<C: IntoIterator>` names the item
//! of `Self::Bag: IntoIterator`. A protocol's existential fixes only its primary associated
//! types, so a requirement that names one is callable on the object only where the object fixes
//! it too: each is an associated type of the object's own, which what the object fixes the bound
//! associated type at gives.

use std::cell::RefCell;

use rydshift_ir::call::TraitId;
use rydshift_ir::generics::{GenericParamId, ParamOwner, Placeholder, TraitRef};
use rydshift_ir::std_item::StdTrait;
use rydshift_ir::types::{AssociatedTypeId, StdAssociatedType, TraitObject, Type};

use super::{ObjectAssociated, ObjectMember, ObjectShape};
use crate::SwiftCodegen;
use crate::witnesses::associated::associated_bound_member;

impl<'ir> SwiftCodegen<'ir> {
    /// Each associated type of a bound of an associated type of `shape`'s trait that a method of
    /// its vtable names, as an associated type of the object.
    pub(super) fn bound_items(&self, shape: &ObjectShape<'ir>) -> Option<Vec<ObjectAssociated>> {
        let named = RefCell::new(Vec::new());
        for method in &shape.methods {
            for ty in method
                .method
                .params
                .iter()
                .chain(std::iter::once(&method.method.output))
            {
                ty.replaced(&|part| {
                    if matches!(part, Type::Projection { .. }) {
                        named.borrow_mut().push(part.clone());
                    }
                    None
                });
            }
        }
        let bounds = self.object_associated_bounds(shape)?;
        let mut items: Vec<ObjectAssociated> = Vec::new();
        for projection in named.into_inner() {
            let Type::Projection {
                trait_ref,
                associated: item,
            } = &projection
            else {
                continue;
            };
            // What the bound is of: an associated type of the trait, of `Self`.
            let Type::Projection {
                trait_ref: of,
                associated: bounded,
            } = &trait_ref.self_ty
            else {
                continue;
            };
            if !matches!(&of.self_ty, Type::Parameter(parameter) if parameter.is_self)
                || of.trait_id != TraitId::User(shape.symbol)
            {
                continue;
            }
            let Some(bound) = bounds.iter().find(|bound| {
                bound.bound.trait_id == trait_ref.trait_id
                    && shape
                        .associated
                        .get(bound.associated)
                        .is_some_and(|member| {
                            member.id == ObjectMember::Associated(bounded.clone())
                        })
            }) else {
                continue;
            };
            let member = shape.associated.get(bound.associated)?;
            let label = self.associated_name(item)?;
            let bound_member = associated_bound_member(&member.name, bound.position);
            let name = format!("{bound_member}{label}");
            if items.iter().any(|held| held.name == name) {
                continue;
            }
            let mut witness_path = member.witness_path.clone();
            let held = witness_path.pop()?;
            witness_path.push(associated_bound_member(&held, bound.position));
            witness_path.push(label);
            items.push(ObjectAssociated {
                id: ObjectMember::BoundItem {
                    bound: trait_ref.as_ref().clone(),
                    item: item.clone(),
                },
                name,
                needs_drop: false,
                witness_path,
                bound: Some(projection.clone()),
            });
        }
        Some(items)
    }
}

/// What `item` of `bound`, whose self type is an associated type of an object's trait, is where
/// `object` fixes that type: what the standard library's `into_iter` makes of an iterable of its
/// own, or the projection at the fixed type.
pub(super) fn fixed_bound_item(
    name: &str,
    bound: &TraitRef,
    item: &AssociatedTypeId,
    object: &TraitObject,
) -> Option<Type> {
    let Type::Projection { associated, .. } = &bound.self_ty else {
        return None;
    };
    let fixed = object
        .associated
        .iter()
        .find(|(id, _)| id == associated)
        .map(|(_, ty)| ty.clone())?;
    // An object a protocol or a witness opens at names of its own declares this one by its name
    // beside them.
    if let Type::Parameter(parameter) = &fixed
        && parameter.owner == ParamOwner::Placeholder(Placeholder::ObjectMember)
    {
        return Some(Type::Parameter(GenericParamId {
            index: 0,
            name: name.to_owned(),
            is_self: false,
            owner: ParamOwner::Placeholder(Placeholder::ObjectMember),
        }));
    }
    if bound.trait_id == TraitId::Std(StdTrait::IntoIterator)
        && let Some((made_item, iterator)) = fixed.made_into_iterator()
    {
        match item {
            AssociatedTypeId::Std(StdAssociatedType::Item) => return Some(made_item),
            AssociatedTypeId::Std(StdAssociatedType::IntoIter) => return Some(iterator),
            AssociatedTypeId::Std(_) | AssociatedTypeId::User(_) => {}
        }
    }
    Some(Type::Projection {
        trait_ref: Box::new(TraitRef {
            trait_id: bound.trait_id,
            self_ty: fixed,
            arguments: bound.arguments.clone(),
        }),
        associated: item.clone(),
    })
}
