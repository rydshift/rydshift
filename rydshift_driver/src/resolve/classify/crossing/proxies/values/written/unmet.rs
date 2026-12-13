//! Which methods of an island value's traits no code calls, which the island value leaves to the
//! trait's default.

use rustc_hir::def_id::DefId;
use rustc_middle::ty::{self, Ty, TyCtxt, TypeVisitableExt, Upcast};
use rustc_type_ir::Interner;

use super::super::super::methods::{Numbered, method_args};
use super::super::super::unbuildable_answer;
use super::super::{Associated, Family, key_of};
use crate::resolve::Resolver;
use crate::resolve::classify::bounds::only_an_island_meets;
use crate::resolve::selection::holds;

/// Whether `method` of `trait_ref` answers a type of the trait's crate, holding the island value,
/// that no other crate builds (`unbuildable_answer`).
pub(super) fn unbuilt<'tcx>(
    tcx: TyCtxt<'tcx>,
    trait_ref: ty::TraitRef<'tcx>,
    method: DefId,
) -> bool {
    let (arguments, _) = method_args(tcx, method, trait_ref, Numbered::IslandValue);
    let output = tcx
        .fn_sig(method)
        .instantiate(tcx, arguments)
        .skip_normalization()
        .skip_binder()
        .output();
    unbuildable_answer(tcx, trait_ref.def_id, output, trait_ref.self_ty())
}

/// Whether a bound of `method` of `trait_ref`, whose `Self` is an island value of `family`, on
/// an island value of the family does not hold: the program's impls of it are those of its
/// family's bounds, so no code calls the method. An associated type that is an island value of
/// its own is no type but itself, so a bound that equates it to another shape never holds. A
/// bound on a type that names none of the method's own parameters, at arguments that do, as
/// `Iterator::partial_cmp`'s `Self::Item: PartialOrd<I::Item>`, is one the island's generic code
/// cannot prove of the island's types, so the method is left to its default there too. So is
/// one whose own type parameter is bound by a trait at an island value of the family's or of a
/// sibling's (`for_each` of an iterator of them), or equated to a type that holds an island value
/// (`Iterator::unzip`): the table holds the island's own values, which no proxy takes or is. So
/// is one whose own type parameter's associated type is bound at one of the family's island
/// values (`Iterator::try_find`'s `R::Residual: Residual<Option<Self::Item>>`). So is one whose
/// bound only an island's impl meets, which no translated code has.
pub(super) fn unmet<'tcx>(
    resolver: &Resolver<'tcx>,
    family: &Family<'tcx>,
    trait_ref: ty::TraitRef<'tcx>,
    method: DefId,
) -> bool {
    let tcx = resolver.tcx;
    let (arguments, _) = method_args(tcx, method, trait_ref, Numbered::IslandValue);
    let clauses: Vec<ty::Clause<'tcx>> = tcx
        .clauses_of(method)
        .instantiate_own(tcx, arguments)
        .map(|(clause, _)| clause.skip_normalization())
        .collect();
    let own: Vec<Ty<'tcx>> = arguments
        .iter()
        .skip(trait_ref.args.len())
        .filter_map(|argument| argument.as_type())
        .collect();
    let names_own = |argument: ty::GenericArg<'tcx>| {
        argument
            .walk()
            .filter_map(|part| part.as_type())
            .any(|part| own.contains(&part))
    };
    let unprovable = clauses
        .iter()
        .filter_map(|clause| clause.as_trait_clause())
        .any(|predicate| {
            let predicate = predicate.skip_binder();
            !names_own(predicate.self_ty().into())
                && predicate.trait_ref.args.iter().skip(1).any(names_own)
        });
    if unprovable {
        return true;
    }
    // An associated type of the method's own parameter is the program's, whose impls are at the
    // program's types: the island's proxy of it has none at the family's own island values.
    let projected_own = clauses
        .iter()
        .filter_map(|clause| clause.as_trait_clause())
        .any(|predicate| {
            let predicate = family.fixing(tcx, predicate.skip_binder());
            let subject = predicate.self_ty();
            matches!(subject.kind(), ty::Alias(_, alias) if alias.kind.try_to_projection().is_some())
                && names_own(subject.into())
                && predicate.trait_ref.args.iter().skip(1).any(|argument| {
                    argument
                        .walk()
                        .filter_map(|part| part.as_type())
                        .any(|part| family.place(tcx, part).is_some())
                })
        });
    if projected_own {
        return true;
    }
    // An island value of the family, of a sibling's, or a slot type the family names is in the
    // island the island's type or the slot's proxy, which no proxy of the method's own type
    // parameters takes or equals.
    let island_typed = |ty: Ty<'tcx>| {
        ty.walk().filter_map(|part| part.as_type()).any(|part| {
            family.place(tcx, part).is_some()
                || family.sibling_place(tcx, part).is_some()
                || family
                    .mentioned
                    .iter()
                    .any(|known| key_of(tcx, *known) == key_of(tcx, part))
        })
    };
    let names_island_value = |argument: ty::GenericArg<'tcx>| {
        argument
            .walk()
            .filter_map(|part| part.as_type())
            .any(|part| {
                family.place(tcx, part).is_some() || family.sibling_place(tcx, part).is_some()
            })
    };
    let hands_island_values = clauses
        .iter()
        .any(|clause| match clause.kind().skip_binder() {
            ty::ClauseKind::Trait(predicate) => {
                let predicate = family.fixing(tcx, predicate);
                names_own(predicate.self_ty().into())
                    && predicate
                        .trait_ref
                        .args
                        .iter()
                        .skip(1)
                        .any(names_island_value)
            }
            ty::ClauseKind::Projection(predicate) => {
                let predicate = family.fixing(tcx, predicate);
                names_own(predicate.projection_term.self_ty().into())
                    && names_island_value(predicate.term.into_arg())
            }
            ty::ClauseKind::RegionOutlives(_)
            | ty::ClauseKind::TypeOutlives(_)
            | ty::ClauseKind::ConstArgHasType(..)
            | ty::ClauseKind::WellFormed(_)
            | ty::ClauseKind::ConstEvaluatable(_)
            | ty::ClauseKind::HostEffect(_)
            | ty::ClauseKind::UnstableFeature(_) => false,
        });
    if hands_island_values {
        return true;
    }
    let equated = clauses
        .iter()
        .filter_map(|clause| clause.as_projection_clause())
        .any(|predicate| {
            let predicate = predicate.skip_binder();
            let bound = family.fixing(tcx, predicate.projection_term.self_ty());
            let Some(node) = family
                .place(tcx, bound)
                .and_then(|place| family.nodes.get(place))
            else {
                return false;
            };
            let Some(term) = predicate
                .term
                .as_type()
                .filter(|term| !matches!(term.kind(), ty::Param(_)))
            else {
                return false;
            };
            let associated =
                Associated::new(tcx, predicate.def_id(), predicate.projection_term.args);
            node.free_at(&associated).is_some()
                || node.fixed_at(&associated).is_some_and(|fixed| {
                    let fixed = family.fixing(tcx, fixed);
                    // A slot type's island type is its proxy, which is no tuple or reference either.
                    let slot = family
                        .mentioned
                        .iter()
                        .any(|known| key_of(tcx, *known) == key_of(tcx, fixed));
                    family.place(tcx, fixed).is_some()
                        || slot
                        || (names_own(term.into()) && island_typed(fixed))
                        || unlike(tcx, fixed, term)
                })
        });
    equated
        || clauses.iter().any(|clause| {
            // An associated type the bounds fix is the island value they fix it to, or a type of
            // its own, an island value of another family among them, which the solver answers for.
            let clause = family.fixing(tcx, *clause);
            let Some(bound) = clause.as_trait_clause() else {
                return false;
            };
            let bound = tcx.instantiate_bound_regions_with_erased(bound).trait_ref;
            unmet_by(tcx, family, clause)
                || (!bound.has_non_region_param()
                    && only_an_island_meets(resolver, ty::TypingEnv::fully_monomorphized(), bound))
        })
}

/// Whether `clause`, a trait bound on an island value of `family` or of a sibling's, a tuple of
/// them, or a type that names no parameter, does not hold. A tuple implements a trait of the
/// standard library's only where each of its fields does, against the matching field of each
/// other argument that is a tuple.
fn unmet_by<'tcx>(tcx: TyCtxt<'tcx>, family: &Family<'tcx>, clause: ty::Clause<'tcx>) -> bool {
    let Some(predicate) = clause.as_trait_clause() else {
        return false;
    };
    let required = predicate.def_id();
    if [
        rustc_attr_ir::LangItem::MetaSized,
        rustc_attr_ir::LangItem::PointeeSized,
    ]
    .into_iter()
    .any(|item| tcx.is_lang_item(required, item))
    {
        return false;
    }
    if !clause.has_non_region_param() {
        return !holds(tcx, ty::TypingEnv::fully_monomorphized(), clause);
    }
    let predicate = tcx.instantiate_bound_regions_with_erased(predicate);
    let ty = predicate.self_ty();
    let node = match (family.place(tcx, ty), family.sibling_place(tcx, ty)) {
        (Some(place), _) => family.nodes.get(place),
        (None, Some((index, place))) => family
            .siblings
            .get(index)
            .and_then(|sibling| sibling.family.nodes.get(place)),
        // A slot type's proxy implements what the function whose call gave the island value
        // asks of it, and its supertraits.
        (None, None)
            if let Some(index) = family
                .mentioned
                .iter()
                .position(|slot| key_of(tcx, *slot) == key_of(tcx, ty)) =>
        {
            return !family.mention_bounds.get(index).is_some_and(|bounds| {
                bounds.iter().any(|known| {
                    known.def_id == required
                        || Interner::supertrait_def_ids(tcx, known.def_id)
                            .any(|implied| implied == required)
                })
            });
        }
        (None, None) => {
            let standard = [
                rustc_span::sym::core,
                rustc_span::sym::alloc,
                rustc_span::sym::std,
            ]
            .contains(&tcx.crate_name(required.krate));
            let ty::Tuple(fields) = *ty.kind() else {
                return false;
            };
            if !standard {
                return false;
            }
            let others: Option<Vec<&ty::List<Ty<'tcx>>>> = predicate
                .trait_ref
                .args
                .iter()
                .skip(1)
                .map(
                    |argument| match argument.as_type().map(|other| *other.kind()) {
                        Some(ty::Tuple(parts)) if parts.len() == fields.len() => Some(parts),
                        _ => None,
                    },
                )
                .collect();
            let Some(others) = others else {
                return false;
            };
            return fields.iter().enumerate().any(|(index, field)| {
                let arguments: Vec<ty::GenericArg<'tcx>> = std::iter::once(field.into())
                    .chain(
                        others
                            .iter()
                            .filter_map(|parts| parts.get(index).copied())
                            .map(Into::into),
                    )
                    .collect();
                let trait_ref = ty::TraitRef::new(tcx, required, arguments);
                unmet_by(tcx, family, trait_ref.upcast(tcx))
            });
        }
    };
    let Some(node) = node else {
        return false;
    };
    if tcx.is_lang_item(required, rustc_attr_ir::LangItem::Sized) {
        return !node.sized;
    }
    !node.traits.iter().any(|known| known.def_id() == required)
}

/// Whether `fixed`, a type that names no parameter, is of another shape than `term`, so that no
/// choice of `term`'s parameters makes the two one type.
fn unlike<'tcx>(tcx: TyCtxt<'tcx>, fixed: Ty<'tcx>, term: Ty<'tcx>) -> bool {
    if fixed.has_non_region_param() {
        return false;
    }
    if !term.has_non_region_param() {
        return tcx.erase_and_anonymize_regions(fixed) != tcx.erase_and_anonymize_regions(term);
    }
    match (fixed.kind(), term.kind()) {
        (_, ty::Param(_) | ty::Alias(..)) => false,
        (ty::Adt(fixed, _), ty::Adt(term, _)) => fixed.did() != term.did(),
        (ty::Tuple(fixed), ty::Tuple(term)) => fixed.len() != term.len(),
        (ty::Ref(_, _, fixed), ty::Ref(_, _, term)) => fixed != term,
        (fixed, term) => std::mem::discriminant(fixed) != std::mem::discriminant(term),
    }
}
