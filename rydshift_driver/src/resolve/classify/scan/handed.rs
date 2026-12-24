//! Whether a function hands what it calls of the program's a reference to a run: a value of a type
//! parameter bound by a function trait or by a trait of the crate's, or a trait object of one. A
//! run it was lent may be what it hands, which the program then finds in its own allocation.

use rustc_hir::def_id::{DefId, LocalDefId};
use rustc_middle::ty::{ClauseKind, Ty, TyCtxt, TyKind};

use super::holds_run;

/// Whether `ty` is or holds a reference to a run.
fn lends_run<'tcx>(tcx: TyCtxt<'tcx>, ty: Ty<'tcx>) -> bool {
    ty.walk()
        .filter_map(|part| part.as_type())
        .any(|part| matches!(part.kind(), TyKind::Ref(_, pointee, _) if holds_run(tcx, *pointee)))
}

/// Whether a method of `trait_id`, a trait of the crate's, is handed a reference to a run.
fn trait_lends_run(tcx: TyCtxt<'_>, trait_id: DefId) -> bool {
    trait_id.is_local()
        && tcx
            .associated_items(trait_id)
            .in_definition_order()
            .filter(|item| item.is_fn())
            .any(|item| {
                tcx.fn_sig(item.def_id)
                    .instantiate_identity()
                    .skip_normalization()
                    .skip_binder()
                    .inputs()
                    .iter()
                    .any(|input| lends_run(tcx, *input))
            })
}

/// Whether the function `def`, which takes `inputs`, hands what it calls of the program's a
/// reference to a run.
pub(super) fn hands_runs<'tcx>(tcx: TyCtxt<'tcx>, def: LocalDefId, inputs: &[Ty<'tcx>]) -> bool {
    let bound =
        tcx.param_env(def)
            .caller_bounds()
            .any(|clause| match clause.kind().skip_binder() {
                ClauseKind::Trait(bound)
                    if tcx.fn_trait_kind_from_def_id(bound.def_id()).is_some() =>
                {
                    bound
                        .trait_ref
                        .args
                        .types()
                        .nth(1)
                        .is_some_and(|arguments| lends_run(tcx, arguments))
                }
                ClauseKind::Trait(bound) => trait_lends_run(tcx, bound.def_id()),
                _ => false,
            });
    bound
        || inputs.iter().any(|input| {
            input
                .walk()
                .filter_map(|part| part.as_type())
                .any(|part| match part.kind() {
                    TyKind::Dynamic(predicates, ..) => {
                        predicates.principal().is_some_and(|principal| {
                            let principal = principal.skip_binder();
                            if tcx.fn_trait_kind_from_def_id(principal.def_id).is_some() {
                                principal
                                    .args
                                    .types()
                                    .next()
                                    .is_some_and(|arguments| lends_run(tcx, arguments))
                            } else {
                                trait_lends_run(tcx, principal.def_id)
                            }
                        })
                    }
                    _ => false,
                })
        })
}
