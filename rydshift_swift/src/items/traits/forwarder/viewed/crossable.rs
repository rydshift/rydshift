//! The members of a trait's protocol a view's forwarder crosses, the witnesses of the bounds the
//! trait declares on them, and what the forwarder of a supertrait is instantiated at of them.

use rydshift_ir::call::TraitId;
use rydshift_ir::generics::{GenericArgument, GenericParamId, GenericParamKind, TraitRef};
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
        SwiftType::Any => SwiftType::Any,
    }
}

/// A member of a trait's protocol a view's forwarder crosses: a type parameter or an associated
/// type of the trait with no bound of its own, which generic code may hold otherwise than the
/// caller's impl does.
pub(crate) enum Crossable {
    Parameter(usize, GenericParamId),
    Associated(AssociatedTypeId),
}

/// `ty`, of `supertrait`'s terms, in `trait_item`'s, of which `bound` is the bound on `Self` by
/// `supertrait`: each parameter what `bound` hands it, and each associated type of `Self` what
/// `trait_item` fixes it at.
pub(crate) fn supertrait_terms(
    ty: &Type,
    (trait_item, supertrait): (&Trait, &Trait),
    bound: &TraitRef,
) -> Type {
    fixed_by(ty, trait_item, bound)
        .with_arguments(&|parameter| supertrait_argument(parameter, supertrait, bound))
}

/// `declared`, a bound of `supertrait`'s, in `trait_item`'s terms, as `supertrait_terms` gives
/// them.
fn supertrait_bound_terms(
    declared: &TraitRef,
    (trait_item, supertrait): (&Trait, &Trait),
    bound: &TraitRef,
) -> TraitRef {
    declared
        .map_types(|ty| fixed_by(ty, trait_item, bound))
        .with_arguments(&|parameter| supertrait_argument(parameter, supertrait, bound))
}

/// What `bound`, the bound on `Self` by `supertrait`, hands `parameter`, one of the supertrait's
/// own, a type or a constant.
fn supertrait_argument(
    parameter: &GenericParamId,
    supertrait: &Trait,
    bound: &TraitRef,
) -> Option<GenericArgument> {
    if parameter.is_self {
        return None;
    }
    supertrait
        .generics
        .params
        .iter()
        .filter(|param| !param.id.is_self)
        .position(|param| param.id == *parameter)
        .and_then(|position| bound.arguments.get(position))
        .cloned()
}

/// `ty`, each associated type of `Self` it names what `trait_item` fixes it at, as `bound`
/// names it.
fn fixed_by(ty: &Type, trait_item: &Trait, bound: &TraitRef) -> Type {
    ty.replaced(&|part| match part {
        Type::Projection {
            trait_ref,
            associated,
        } if matches!(&trait_ref.self_ty, Type::Parameter(parameter) if parameter.is_self) => {
            trait_item
                .generics
                .projections
                .iter()
                .find(|equality| {
                    matches!(&equality.projection, Type::Projection { trait_ref, associated: fixed }
                            if **trait_ref == *bound && fixed == associated)
                })
                .map(|equality| equality.value.clone())
        }
        Type::Parameter(_)
        | Type::Projection { .. }
        | Type::Unit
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
        | Type::Host(_) => None,
    })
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

    /// What generic code, or the caller as `named` names the forwarder's generics, holds each
    /// member `view_crossed_members` names of the trait `bound`, a bound on `Self` of
    /// `trait_item`, a trait of the crate's, as, inside the forwarder of views of `trait_item`:
    /// the forwarder's own of a parameter of `trait_item` it crosses that `bound` hands it, and
    /// the impl's otherwise.
    pub(super) fn supertrait_seen(
        &self,
        trait_item: &Trait,
        bound: &TraitRef,
        named: fn(&str) -> String,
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
                    Some(SwiftType::named(&named(name), &[]))
                }
                Crossable::Parameter(..) | Crossable::Associated(_) => None,
            })
        };
        self.view_crossed_members(supertrait)
            .iter()
            .map(|(_, member)| match member {
                Crossable::Parameter(position, _) => bound.types().nth(*position).and_then(seen_of),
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

    /// The witness inside the forwarder of views of `trait_item` of each bound
    /// `view_crossed_bounds` names of the trait of `bound`, a bound on `Self` of `trait_item`,
    /// where the forwarder of `bound` takes a member it bounds as the forwarder's own: the
    /// forwarder's own witness of the same bound of `trait_item`, which a trait whose supertrait
    /// bounds a parameter it hands declares too, and the impl's otherwise. Err where the bound
    /// names such a member otherwise than as what it bounds, or `trait_item` declares no such
    /// bound.
    pub(super) fn supertrait_seen_bounds(
        &self,
        trait_item: &Trait,
        bound: &TraitRef,
    ) -> Result<Vec<Option<SwiftType>>, &'static str> {
        const UNMATCHED: &str = "a bound a supertrait of a trait of the crate's declares on a parameter the trait hands it that the trait does not declare alike, or that names the parameter beside the type it bounds, as the bound of a type parameter generic code takes an iterator of a closure for";
        let TraitId::User(symbol) = bound.trait_id else {
            return Ok(Vec::new());
        };
        let Some(supertrait) = self.context.index.trait_item(symbol) else {
            return Ok(Vec::new());
        };
        let own = self.view_crossed_members(trait_item);
        let own_bounds = self.view_crossed_bounds(trait_item);
        // Whether `ty` names a parameter of `trait_item` its forwarder takes as its own.
        let names_seen = |ty: &Type| {
            let mut named = Vec::new();
            ty.collect_parameters(&mut named);
            named.iter().any(|parameter| {
                own.iter().any(|(_, member)| {
                    matches!(member, Crossable::Parameter(_, param) if param == parameter)
                })
            })
        };
        let mut seen = Vec::new();
        for (_, declared) in self.view_crossed_bounds(supertrait) {
            let mapped = supertrait_bound_terms(&declared, (trait_item, supertrait), bound);
            if !names_seen(&mapped.self_ty) && !mapped.types().any(names_seen) {
                seen.push(None);
                continue;
            }
            let Some((name, _)) = own_bounds
                .iter()
                .find(|(_, held)| *held == mapped)
                .filter(|_| !mapped.types().any(names_seen))
            else {
                return Err(UNMATCHED);
            };
            seen.push(Some(SwiftType::named(&seen_name(name), &[])));
        }
        Ok(seen)
    }
}
