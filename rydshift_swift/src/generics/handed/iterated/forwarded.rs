//! What a view's forwarder of a bound of the crate's is instantiated at, beside the caller's
//! impl: what the callee holds each member of the trait as, where it holds what the bound hands
//! the member or fixes it at otherwise than the caller, and, for each bound the trait declares on
//! such a member, that bound at the callee's types with how the callee holds what it bounds: its
//! witness is the one the call hands for it, or, where the call hands none, the one written at the
//! callee's form from the proof at the caller's types the bound's proof carries of it. A view's
//! `AsRef<[T]>` is instantiated at what the callee holds the elements as.

use rydshift_ir::call::TraitId;
use rydshift_ir::generics::{
    GenericArgument, GenericParamId, Generics, ProjectionEquality, TraitRef,
};
use rydshift_ir::item::Trait;
use rydshift_ir::std_item::StdTrait;
use rydshift_ir::std_item::traits::ViewTrait;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::{AssociatedTypeId, Type};

use super::super::super::callables::callable;
use super::super::super::crossed::Instantiation;
use crate::SwiftCodegen;
use crate::items::traits::forwarder::viewed::Crossable;
use crate::swift::Type as SwiftType;

/// How deep the bounds of members a view's forwarder is instantiated at nest at most: a member
/// that is the view itself is bounded by a trait whose own members are bounded in turn. A proof
/// carries its members' proofs three deep, the driver's `MEMBER_DEPTH`, and the deepest of these
/// asks one deeper than it nests.
const NESTED: usize = 2;

/// A bound of the crate's of a parameter handed a view, with what its forwarder is instantiated
/// at.
pub(crate) struct Forwarded {
    pub(super) bound: TraitRef,
    /// What the callee holds each member `view_crossed_members` names as, where it holds it
    /// otherwise than the caller.
    pub(super) seen: Vec<Option<SwiftType>>,
    /// What the caller holds each of those members as, where the callee holds it otherwise.
    pub(super) callers: Vec<Option<SwiftType>>,
    /// Each bound `view_crossed_bounds` names, where the callee holds the member it is of
    /// otherwise.
    pub(super) bounds: Vec<Option<MemberBound>>,
    /// How the callee holds the types it names, which the objects the forwarder crosses name.
    pub(super) callee: Callee,
}

/// How the callee of the code handing a view holds the types it names: as `instantiation` holds
/// them, a type naming the view as `viewing` does, each associated type it fixes as `projections`
/// say, those of the bound's trait as `fixed` says, each parameter it takes as a function by a
/// bound of it by a function trait where it is among `located`, and as any where `callables`.
#[derive(Clone)]
pub(crate) struct Callee {
    pub(super) instantiation: Instantiation,
    pub(super) viewing: Instantiation,
    pub(super) projections: Vec<ProjectionEquality>,
    pub(super) fixed: Vec<(AssociatedTypeId, Type)>,
    pub(super) located: Vec<GenericParamId>,
    pub(super) callables: bool,
}

/// A bound a trait of the crate's declares on a member the callee holds otherwise than the caller.
pub(crate) struct MemberBound {
    /// The bound at the callee's types.
    pub(super) bound: TraitRef,
    /// The bound at the caller's types: what the proof the bound's proof carries of it proves.
    pub(super) at_caller: TraitRef,
    pub(super) held: MemberHeld,
}

/// How the callee holds the type a bound of a member bounds.
pub(crate) enum MemberHeld {
    /// A parameter it takes as a function, by a bound of it by a function trait where `located`,
    /// while one of its bounds is one where `callables`, as the runtime's `Owning` where `owning`.
    Function {
        param: GenericParamId,
        located: bool,
        callables: bool,
        owning: bool,
    },
    /// The parameter handed the view, whose own forwarder of the bound is instantiated so.
    Viewed(Box<Forwarded>),
    /// A type that holds the view or a function inside another, or a bound naming one beside
    /// the type it bounds.
    Nested,
}

/// `ty`, of `trait_item`'s terms, at the callee's: its `Self` the bound's, each type parameter
/// what the bound hands it, and each associated type it names of `Self` what the bound fixes it
/// at, where it does.
pub(super) fn at_callee(
    ty: &Type,
    trait_item: &Trait,
    bound: &TraitRef,
    fixed: &[(&AssociatedTypeId, &Type)],
) -> Type {
    fixed_projections(ty, fixed)
        .with_arguments(&|parameter| callee_argument(parameter, trait_item, bound))
}

/// `declared`, a bound `trait_item` declares, at the callee's types, as `at_callee` gives them.
fn bound_at_callee(
    declared: &TraitRef,
    trait_item: &Trait,
    bound: &TraitRef,
    fixed: &[(&AssociatedTypeId, &Type)],
) -> TraitRef {
    declared
        .map_types(|ty| fixed_projections(ty, fixed))
        .with_arguments(&|parameter| callee_argument(parameter, trait_item, bound))
}

/// What `bound` hands `parameter`, one of `trait_item`'s, its `Self` the bound's type.
fn callee_argument(
    parameter: &GenericParamId,
    trait_item: &Trait,
    bound: &TraitRef,
) -> Option<GenericArgument> {
    if parameter.is_self {
        return Some(GenericArgument::Type(bound.self_ty.clone()));
    }
    trait_item
        .generics
        .params
        .iter()
        .filter(|param| !param.id.is_self)
        .position(|param| param.id == *parameter)
        .and_then(|position| bound.arguments.get(position))
        .cloned()
}

/// `ty`, each associated type it names of `Self` what the bound fixes it at, where it does: the
/// callee's types, which name no parameter of the trait's.
fn fixed_projections(ty: &Type, fixed: &[(&AssociatedTypeId, &Type)]) -> Type {
    ty.replaced(&|part| match part {
        Type::Projection {
            trait_ref,
            associated,
        } if matches!(&trait_ref.self_ty, Type::Parameter(parameter) if parameter.is_self) => fixed
            .iter()
            .find(|(id, _)| *id == associated)
            .map(|(_, value)| (*value).clone()),
        Type::Projection { .. }
        | Type::Parameter(_)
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
        let all = || generics.iter().flat_map(|held| &held.bounds);
        let base = Callee {
            instantiation: instantiation.clone(),
            viewing: viewing.clone(),
            projections: generics
                .iter()
                .flat_map(|held| &held.projections)
                .cloned()
                .collect(),
            fixed: Vec::new(),
            located: all()
                .filter(|candidate| callable(candidate.trait_id))
                .filter_map(|candidate| {
                    if let Type::Parameter(param) = &candidate.self_ty {
                        Some(param.clone())
                    } else {
                        None
                    }
                })
                .collect(),
            callables: all().any(|candidate| callable(candidate.trait_id)),
        };
        self.forwarded_at(bound, &base, 0, span)
    }

    /// What the forwarder of views of `bound` is instantiated at, of the callee `base` says
    /// holds the types it names, `depth` bounds of members deep.
    pub(super) fn forwarded_at(
        &self,
        bound: &TraitRef,
        base: &Callee,
        depth: usize,
        span: SpanId,
    ) -> Option<Forwarded> {
        let (instantiation, viewing) = (&base.instantiation, &base.viewing);
        let callee = Callee {
            fixed: base
                .projections
                .iter()
                .filter_map(|equality| {
                    if let Type::Projection {
                        trait_ref,
                        associated,
                    } = &equality.projection
                        && **trait_ref == *bound
                    {
                        Some((associated.clone(), equality.value.clone()))
                    } else {
                        None
                    }
                })
                .collect(),
            ..base.clone()
        };
        let empty = || Forwarded {
            bound: bound.clone(),
            seen: Vec::new(),
            callers: Vec::new(),
            bounds: Vec::new(),
            callee: callee.clone(),
        };
        // The elements a view's `AsRef<[T]>` gives, as the callee holds them.
        if bound.trait_id == TraitId::Std(StdTrait::View(ViewTrait::AsRef))
            && let Some(Type::Slice(element)) = bound.types().next()
        {
            return Some(Forwarded {
                bound: bound.clone(),
                seen: vec![Some(self.callee_type(element, viewing, span)?)],
                callers: Vec::new(),
                bounds: Vec::new(),
                callee,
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
        let fixed: Vec<(&AssociatedTypeId, &Type)> = base
            .projections
            .iter()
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
            Crossable::Parameter(position, _) => bound.types().nth(*position),
            Crossable::Associated(id) => fixed
                .iter()
                .find(|(known, _)| *known == id)
                .map(|(_, value)| *value),
        };
        let crossable = self.view_crossed_members(trait_item);
        let mut seen = Vec::new();
        let mut callers = Vec::new();
        for (_, member) in &crossable {
            match handed_member(member) {
                Some(ty) if crosses(ty) => {
                    seen.push(Some(self.callee_type(ty, viewing, span)?));
                    callers.push(Some(
                        self.swift_type(&instantiation.instantiated(ty), Some(span))?,
                    ));
                }
                Some(_) | None => {
                    seen.push(None);
                    callers.push(None);
                }
            }
        }
        // Each bound of a member the callee holds otherwise, at the callee's types, with how it
        // holds what the bound bounds.
        let mut bounds = Vec::new();
        for (_, declared) in self.view_crossed_bounds(trait_item) {
            let on = bound_at_callee(&declared, trait_item, bound, &fixed);
            if !crosses(&on.self_ty) {
                bounds.push(None);
                continue;
            }
            let held = if on.types().any(crosses) {
                MemberHeld::Nested
            } else if on.self_ty == bound.self_ty && depth < NESTED {
                MemberHeld::Viewed(Box::new(self.forwarded_at(
                    &on,
                    base,
                    depth.saturating_add(1),
                    span,
                )?))
            } else if let Type::Parameter(param) = &on.self_ty
                && instantiation
                    .erased
                    .iter()
                    .any(|erased| erased.param == *param)
            {
                MemberHeld::Function {
                    param: param.clone(),
                    located: callee.located.contains(param),
                    callables: callee.callables,
                    owning: instantiation.owning.contains(param),
                }
            } else {
                MemberHeld::Nested
            };
            let at_caller = TraitRef {
                trait_id: on.trait_id,
                self_ty: instantiation.instantiated(&on.self_ty),
                arguments: on
                    .arguments
                    .iter()
                    .map(|argument| {
                        argument.map_type(|argument| instantiation.instantiated(argument))
                    })
                    .collect(),
            };
            bounds.push(Some(MemberBound {
                bound: on,
                at_caller,
                held,
            }));
        }
        Some(Forwarded {
            bound: bound.clone(),
            seen,
            callers,
            bounds,
            callee,
        })
    }
}
