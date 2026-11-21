//! Whether an item may observe a value of one of its type parameters as itself, rather than only
//! call it: what a back end that holds a function as a plain function of its output language
//! cannot hold a value of the program's that implements a function trait as.

use rustc_hir::def::DefKind;
use rustc_hir::def_id::DefId;
use rustc_middle::ty::{self, ClauseKind, Ty, TyKind};
use rydshift_ir::std_item::StdTrait;

use super::super::Resolver;
use super::super::paths::std_path;

impl<'tcx> Resolver<'tcx> {
    /// Whether the item `def_id` may observe a value of its type parameter `index` as itself: it
    /// is a parameter of a type, a trait or an impl, whose values its fields and methods hand
    /// back; or of a function that may give one back to its caller, through what it returns or
    /// through anything else it is handed that names the parameter, or that is bound by a trait
    /// other than the function traits and the markers. A method of an impl of a trait decides as
    /// the trait's method does, whose requirement it meets.
    pub(super) fn value_observed(&self, def_id: DefId, index: u32) -> bool {
        let tcx = self.tcx;
        if !matches!(tcx.def_kind(def_id), DefKind::Fn | DefKind::AssocFn) {
            return true;
        }
        let parents = tcx.generics_of(def_id).parent_count;
        let Some(own) = usize::try_from(index)
            .ok()
            .and_then(|index| index.checked_sub(parents))
        else {
            return true;
        };
        if matches!(tcx.def_kind(def_id), DefKind::AssocFn)
            && let Some(declared) = tcx.associated_item(def_id).trait_item_def_id()
        {
            return tcx
                .generics_of(declared)
                .own_params
                .get(own)
                .is_none_or(|param| self.value_observed(declared, param.index));
        }
        let names = |ty: Ty<'tcx>| {
            ty.walk().any(|part| {
                part.as_type().is_some_and(
                    |ty| matches!(ty.kind(), TyKind::Param(param) if param.index == index),
                )
            })
        };
        let is_parameter =
            |ty: Ty<'tcx>| matches!(ty.kind(), TyKind::Param(param) if param.index == index);
        let signature = tcx
            .fn_sig(def_id)
            .instantiate_identity()
            .skip_normalization()
            .skip_binder();
        // A value taken or lent shared reaches the caller again only through what else names it.
        let handed_back = signature.inputs().iter().any(|input| {
            let taken = match input.kind() {
                TyKind::Ref(_, referent, ty::Mutability::Not) => is_parameter(*referent),
                _ => is_parameter(*input),
            };
            !taken && names(*input)
        }) || names(signature.output());
        handed_back
            || self
                .own_clauses(def_id, ty::GenericArgs::identity_for_item(tcx, def_id))
                .iter()
                .any(|(clause, _)| match clause.kind().skip_binder() {
                    ClauseKind::Trait(bound) => {
                        let called_or_marked = tcx
                            .fn_trait_kind_from_def_id(bound.def_id())
                            .is_some()
                            || StdTrait::parse(&std_path(tcx, bound.def_id()))
                                .is_some_and(|known| known.is_marker() || known == StdTrait::Clone);
                        let arguments_name = bound
                            .trait_ref
                            .args
                            .iter()
                            .skip(1)
                            .any(|argument| argument.as_type().is_some_and(names));
                        if is_parameter(bound.self_ty()) {
                            !called_or_marked || arguments_name
                        } else {
                            names(bound.self_ty()) || arguments_name
                        }
                    }
                    ClauseKind::Projection(projection) => {
                        let term_names = projection.term.as_type().is_some_and(names);
                        let others_name = projection
                            .projection_term
                            .args
                            .iter()
                            .skip(1)
                            .any(|argument| argument.as_type().is_some_and(names));
                        term_names || others_name
                    }
                    ClauseKind::RegionOutlives(_)
                    | ClauseKind::TypeOutlives(_)
                    | ClauseKind::ConstArgHasType(..)
                    | ClauseKind::WellFormed(_)
                    | ClauseKind::ConstEvaluatable(_)
                    | ClauseKind::HostEffect(_)
                    | ClauseKind::UnstableFeature(_) => false,
                })
    }
}
