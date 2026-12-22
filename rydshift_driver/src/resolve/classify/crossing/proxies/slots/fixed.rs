//! The type parameters a bound of a type of no slot fixes: `Self: Iterator<Item = (A, B)>` of a
//! method of an island value whose `Item` is `(u8, u8)` makes `A` and `B` each a `u8`, which the
//! program calls it at, so no proxy stands for them and each is written as what it is.

use rustc_data_structures::fx::FxHashMap;
use rustc_hir::def_id::LocalDefId;
use rustc_middle::ty::{
    self, Clause, ClauseKind, GenericArgsRef, IsRigid, ParamEnv, Ty, TyCtxt, TypingEnv, TypingMode,
    Unnormalized,
};

use super::super::{clauses_at, names};

/// Each of `def`'s type parameters among `indices` that a bound of a type naming none of them
/// fixes, by rustc's index, and the type it fixes it to.
pub(in crate::resolve) fn fixed_parameters<'tcx>(
    tcx: TyCtxt<'tcx>,
    def: LocalDefId,
    at: Option<GenericArgsRef<'tcx>>,
    indices: &[u32],
) -> FxHashMap<u32, Ty<'tcx>> {
    let all: Vec<Clause<'tcx>> = clauses_at(tcx, def.to_def_id(), at).collect();
    let fixing = |clause: &Clause<'tcx>| match clause.kind().skip_binder() {
        ClauseKind::Projection(predicate) => {
            !names(predicate.projection_term.self_ty(), indices)
                && !names(predicate.projection_term.args, indices)
                && predicate
                    .term
                    .as_type()
                    .is_some_and(|term| names(term, indices))
        }
        _ => false,
    };
    // The type is projected through its impl, not the bound that names the parameters, which
    // would answer the parameters themselves.
    let environment = ParamEnv::new(tcx, all.iter().copied().filter(|clause| !fixing(clause)));
    let typing_env = TypingEnv::new(environment, TypingMode::PostAnalysis);
    let mut fixed = FxHashMap::default();
    for clause in all.iter().filter(|clause| fixing(clause)) {
        let ClauseKind::Projection(predicate) = clause.kind().skip_binder() else {
            continue;
        };
        let Some(term) = predicate.term.as_type() else {
            continue;
        };
        let projection = Ty::new_projection(
            tcx,
            IsRigid::No,
            predicate.def_id(),
            predicate.projection_term.args,
        );
        // A projection the impl leaves to a bound of its own is no type: nothing is fixed.
        let Ok(value) =
            tcx.try_normalize_erasing_regions(typing_env, Unnormalized::new_wip(projection))
        else {
            continue;
        };
        if matches!(value.kind(), ty::Alias(..)) {
            continue;
        }
        unify(term, value, indices, &mut fixed);
    }
    fixed
}

/// Binds each parameter among `indices` `term` holds to the part of `value` in its place, where
/// the two have the same shape there.
fn unify<'tcx>(
    term: Ty<'tcx>,
    value: Ty<'tcx>,
    indices: &[u32],
    fixed: &mut FxHashMap<u32, Ty<'tcx>>,
) {
    if let ty::Param(parameter) = term.kind()
        && indices.contains(&parameter.index)
    {
        fixed.entry(parameter.index).or_insert(value);
        return;
    }
    let parts = match (term.kind(), value.kind()) {
        (ty::Tuple(terms), ty::Tuple(values)) if terms.len() == values.len() => {
            terms.iter().zip(values.iter()).collect()
        }
        (ty::Adt(term_adt, terms), ty::Adt(value_adt, values)) if term_adt == value_adt => {
            terms.types().zip(values.types()).collect()
        }
        (ty::Ref(_, term, term_mutability), ty::Ref(_, value, value_mutability))
            if term_mutability == value_mutability =>
        {
            vec![(*term, *value)]
        }
        (ty::RawPtr(term, term_mutability), ty::RawPtr(value, value_mutability))
            if term_mutability == value_mutability =>
        {
            vec![(*term, *value)]
        }
        (ty::Array(term, _), ty::Array(value, _)) | (ty::Slice(term), ty::Slice(value)) => {
            vec![(*term, *value)]
        }
        _ => Vec::new(),
    };
    for (term, value) in parts {
        unify(term, value, indices, fixed);
    }
}
