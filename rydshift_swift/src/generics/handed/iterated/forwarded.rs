//! What a view's forwarder of a bound of the crate's is instantiated at, beside the caller's
//! impl: what the callee holds each member of the trait as, where it holds what the bound hands
//! the member or fixes it at otherwise than the caller, and, for each bound the trait declares on
//! such a member, the bound of the callee's whose witness the call hands for it, which is that
//! bound's at the callee's types. A view's `AsRef<[T]>` is instantiated at what the callee holds
//! the elements as.

use rydshift_ir::call::TraitId;
use rydshift_ir::generics::{GenericParamKind, Generics, TraitRef};
use rydshift_ir::item::Trait;
use rydshift_ir::std_item::StdTrait;
use rydshift_ir::std_item::traits::ViewTrait;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::{AssociatedTypeId, Type};

use super::super::super::crossed::Instantiation;
use crate::SwiftCodegen;
use crate::items::traits::forwarder::viewed::Crossable;
use crate::swift::Type as SwiftType;

/// A bound of the crate's of a parameter handed a view, with what its forwarder is instantiated
/// at.
pub(crate) struct Forwarded {
    pub(super) bound: TraitRef,
    /// What the callee holds each member `view_crossed_members` names as, where it holds it
    /// otherwise than the caller.
    pub(super) seen: Vec<Option<SwiftType>>,
    /// The callee's bound whose witness the forwarder takes for each bound `view_crossed_bounds`
    /// names, where it holds the member the bound is of otherwise.
    pub(super) bounds: Vec<Option<TraitRef>>,
}

/// `ty`, of `trait_item`'s terms, at the callee's: its `Self` the bound's, each type parameter
/// what the bound hands it, and each associated type it names of `Self` what the bound fixes it
/// at, where it does.
fn at_callee(
    ty: &Type,
    trait_item: &Trait,
    bound: &TraitRef,
    fixed: &[(&AssociatedTypeId, &Type)],
) -> Type {
    let params: Vec<_> = trait_item
        .generics
        .params
        .iter()
        .filter(|param| !param.id.is_self && matches!(param.kind, GenericParamKind::Type))
        .collect();
    ty.replaced(&|part| match part {
        Type::Parameter(parameter) if parameter.is_self => Some(bound.self_ty.clone()),
        Type::Parameter(parameter) => params
            .iter()
            .position(|param| param.id == *parameter)
            .and_then(|position| bound.arguments.get(position))
            .cloned(),
        Type::Projection {
            trait_ref,
            associated,
        } if matches!(&trait_ref.self_ty, Type::Parameter(parameter) if parameter.is_self) => fixed
            .iter()
            .find(|(id, _)| *id == associated)
            .map(|(_, value)| (*value).clone()),
        Type::Projection { .. }
        | Type::Unit
        | Type::Never
        | Type::Bool
        | Type::Char
        | Type::Str
        | Type::Int(_)
        | Type::Float(_)
        | Type::Reference { .. }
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
    /// What the forwarder of views of `bound`, a bound of a parameter handed a view, is
    /// instantiated at beside the caller's impl, of `instantiation`'s types, a type that names the
    /// view held as `viewing`, which holds the parameter as it: what the callee holds the elements
    /// of a view's `AsRef<[T]>` as, and nothing for any other bound of the standard library's.
    pub(super) fn forwarded(
        &self,
        bound: &TraitRef,
        generics: &[&Generics],
        (instantiation, viewing): (&Instantiation, &Instantiation),
        span: SpanId,
    ) -> Option<Forwarded> {
        let empty = || Forwarded {
            bound: bound.clone(),
            seen: Vec::new(),
            bounds: Vec::new(),
        };
        // The elements a view's `AsRef<[T]>` gives, as the callee holds them.
        if bound.trait_id == TraitId::Std(StdTrait::View(ViewTrait::AsRef))
            && let Some(Type::Slice(element)) = bound.arguments.first()
        {
            return Some(Forwarded {
                bound: bound.clone(),
                seen: vec![Some(self.callee_type(element, viewing, span)?)],
                bounds: Vec::new(),
            });
        }
        let TraitId::User(symbol) = bound.trait_id else {
            return Some(empty());
        };
        let Some(trait_item) = self.context.index.trait_item(symbol) else {
            self.error(span, "rydshift: a trait the crate does not have");
            return None;
        };
        let names_view = |ty: &Type| {
            let mut named = Vec::new();
            ty.collect_parameters(&mut named);
            named
                .iter()
                .any(|parameter| Type::Parameter((*parameter).clone()) == bound.self_ty)
        };
        let crosses = |ty: &Type| names_view(ty) || self.held_otherwise(ty, instantiation);
        let fixed: Vec<(&AssociatedTypeId, &Type)> = generics
            .iter()
            .flat_map(|held| &held.projections)
            .filter_map(|equality| {
                if let Type::Projection {
                    trait_ref,
                    associated,
                } = &equality.projection
                    && **trait_ref == *bound
                {
                    Some((associated, &equality.value))
                } else {
                    None
                }
            })
            .collect();
        // What the bound hands each member or fixes it at, of the callee's types.
        let handed_member = |member: &Crossable| match member {
            Crossable::Parameter(position, _) => bound.arguments.get(*position),
            Crossable::Associated(id) => fixed
                .iter()
                .find(|(known, _)| *known == id)
                .map(|(_, value)| *value),
        };
        let crossable = self.view_crossed_members(trait_item);
        let mut seen = Vec::new();
        for (_, member) in &crossable {
            seen.push(match handed_member(member) {
                Some(ty) if crosses(ty) => Some(self.callee_type(ty, viewing, span)?),
                Some(_) | None => None,
            });
        }
        // The bound the callee takes a witness of for each bound of a member it holds otherwise:
        // the trait's, at the callee's types.
        let mut bounds = Vec::new();
        for (_, declared) in self.view_crossed_bounds(trait_item) {
            let on = at_callee(&declared.self_ty, trait_item, bound, &fixed);
            bounds.push(crosses(&on).then(|| {
                TraitRef {
                    trait_id: declared.trait_id,
                    self_ty: on,
                    arguments: declared
                        .arguments
                        .iter()
                        .map(|argument| at_callee(argument, trait_item, bound, &fixed))
                        .collect(),
                }
            }));
        }
        Some(Forwarded {
            bound: bound.clone(),
            seen,
            bounds,
        })
    }
}
