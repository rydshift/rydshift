//! The members of a trait's protocol a view's forwarder crosses, the witnesses of the bounds the
//! trait declares on them, and what the forwarder of a supertrait is instantiated at of them.

use rydshift_ir::call::TraitId;
use rydshift_ir::generics::{GenericParamId, GenericParamKind, TraitRef};
use rydshift_ir::item::Trait;
use rydshift_ir::types::{AssociatedTypeId, Type};

use super::super::members::member_name;
use super::seen_name;
use crate::SwiftCodegen;
use crate::generics::own_bound;
use crate::swift::Type as SwiftType;
use crate::witnesses::associated::{associated_bound_member, bound_member};

/// `ty`, a type of a protocol's requirement, with each member of the protocol it names `member`
/// says of it.
pub(super) fn in_forwarder(
    ty: &SwiftType,
    member: &dyn Fn(&str) -> Option<SwiftType>,
) -> SwiftType {
    if let Some(found) = member_name(ty).and_then(member) {
        return found;
    }
    // A member of a member, `Bound1.Value`, is of what the forwarder says the first is.
    if let SwiftType::Named { path, arguments } = ty
        && let [first, rest @ ..] = path.as_slice()
        && !rest.is_empty()
        && arguments.is_empty()
        && let Some(base) = member(first)
    {
        return rest.iter().fold(base, |base, name| SwiftType::Member {
            base: Box::new(base),
            name: name.clone(),
            arguments: Vec::new(),
        });
    }
    let each = |parts: &[SwiftType]| {
        parts
            .iter()
            .map(|part| in_forwarder(part, member))
            .collect()
    };
    match ty {
        SwiftType::Named { path, arguments } => SwiftType::Named {
            path: path.clone(),
            arguments: each(arguments),
        },
        SwiftType::Tuple(parts) => SwiftType::Tuple(each(parts)),
        SwiftType::Opaque(parts) => SwiftType::Opaque(each(parts)),
        SwiftType::Metatype(inner) => SwiftType::Metatype(Box::new(in_forwarder(inner, member))),
        SwiftType::Existential(inner) => {
            SwiftType::Existential(Box::new(in_forwarder(inner, member)))
        }
        SwiftType::Function {
            params,
            throws,
            output,
        } => SwiftType::Function {
            params: each(params),
            throws: throws.clone(),
            output: Box::new(in_forwarder(output, member)),
        },
        SwiftType::Member {
            base,
            name,
            arguments,
        } => SwiftType::Member {
            base: Box::new(in_forwarder(base, member)),
            name: name.clone(),
            arguments: each(arguments),
        },
        SwiftType::Conforming => SwiftType::Conforming,
    }
}

/// A member of a trait's protocol a view's forwarder crosses: a type parameter or an associated
/// type of the trait with no bound of its own, which generic code may hold otherwise than the
/// caller's impl does.
pub(crate) enum Crossable {
    Parameter(usize, GenericParamId),
    Associated(AssociatedTypeId),
}

impl SwiftCodegen<'_> {
    /// The members of `trait_item`'s protocol a view's forwarder crosses, by their names in it:
    /// its type parameters, then its associated types.
    pub(crate) fn view_crossed_members(&self, trait_item: &Trait) -> Vec<(String, Crossable)> {
        let mut crossed = Vec::new();
        for (position, param) in trait_item
            .generics
            .params
            .iter()
            .filter(|param| !param.id.is_self && matches!(param.kind, GenericParamKind::Type))
            .enumerate()
        {
            crossed.push((
                self.trait_parameter_name(trait_item, &param.id),
                Crossable::Parameter(position, param.id.clone()),
            ));
        }
        for declared in &trait_item.associated_types {
            if !declared.has_own_generics
                && let Some(name) = self.associated_name(&declared.id)
            {
                crossed.push((name, Crossable::Associated(declared.id.clone())));
            }
        }
        crossed
    }

    /// The witnesses of `trait_item`'s protocol of the bounds the trait declares on the members
    /// `view_crossed_members` names, by their names in it, with each bound: the witness of each
    /// is what generic code holds a witness of the bound as, where it holds the member otherwise.
    pub(crate) fn view_crossed_bounds(&self, trait_item: &Trait) -> Vec<(String, TraitRef)> {
        let own = own_bound(trait_item);
        let mut bounds = Vec::new();
        for (position, bound) in trait_item.generics.bounds.iter().enumerate() {
            if Some(position) != own
                && matches!(&bound.self_ty, Type::Parameter(param) if !param.is_self)
                && self.witnessed(bound)
            {
                bounds.push((bound_member(position), bound.clone()));
            }
        }
        for declared in &trait_item.associated_types {
            if declared.has_own_generics {
                continue;
            }
            let Some(name) = self.associated_name(&declared.id) else {
                continue;
            };
            for (position, bound) in declared.bounds.iter().enumerate() {
                if self.witnessed(bound) {
                    bounds.push((associated_bound_member(&name, position), bound.clone()));
                }
            }
        }
        bounds
    }

    /// What generic code holds each member `view_crossed_members` names of the trait `bound`, a bound
    /// on `Self` of `trait_item`, a trait of the crate's, as, inside the forwarder of views of
    /// `trait_item`: the forwarder's own of a parameter of `trait_item` it crosses that `bound`
    /// hands it, and the impl's otherwise.
    pub(super) fn supertrait_seen(
        &self,
        trait_item: &Trait,
        bound: &TraitRef,
    ) -> Vec<Option<SwiftType>> {
        let TraitId::User(symbol) = bound.trait_id else {
            return Vec::new();
        };
        let Some(supertrait) = self.context.index.trait_item(symbol) else {
            return Vec::new();
        };
        let own = self.view_crossed_members(trait_item);
        let seen_of = |ty: &Type| {
            own.iter().find_map(|(name, member)| match member {
                Crossable::Parameter(_, param) if *ty == Type::Parameter(param.clone()) => {
                    Some(SwiftType::named(&seen_name(name), &[]))
                }
                Crossable::Parameter(..) | Crossable::Associated(_) => None,
            })
        };
        self.view_crossed_members(supertrait)
            .iter()
            .map(|(_, member)| match member {
                Crossable::Parameter(position, _) => {
                    bound.arguments.get(*position).and_then(seen_of)
                }
                Crossable::Associated(id) => trait_item
                    .generics
                    .projections
                    .iter()
                    .find(|equality| {
                        matches!(&equality.projection, Type::Projection { trait_ref, associated }
                            if **trait_ref == *bound && associated == id)
                    })
                    .and_then(|equality| seen_of(&equality.value)),
            })
            .collect()
    }
}
