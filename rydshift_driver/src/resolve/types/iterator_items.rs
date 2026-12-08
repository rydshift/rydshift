//! What an iterator type yields, under what it is an iterator where only its impl says.

use rustc_hir::def_id::DefId;
use rustc_middle::traits::ObligationCause;
use rustc_middle::ty::{
    self, GenericArgKind, GenericArgsRef, IsRigid, ParamEnv, TraitRef, Ty, TyCtxt, TyKind,
    TypingEnv, Unnormalized, Upcast,
};
use rustc_span::sym;
use rustc_trait_selection::traits::normalize_param_env_or_error;
use rydshift_ir::std_item::StdType;
use rydshift_ir::std_item::iterator_type::StdIterator;

use super::super::Resolver;
use super::super::selection::select_impl;

impl<'tcx> Resolver<'tcx> {
    /// What an iterator of type `ty` yields. `None` when `ty` is not an iterator. A standard
    /// adapter a type holds at a parameter it does not bound by `Iterator`, as itertools'
    /// `Interleave<I, J>` holds `Fuse<I>`, yields what that parameter would as an iterator: no
    /// value of it is made but of one.
    pub(in crate::resolve) fn iterator_item(&self, ty: Ty<'tcx>) -> Option<Ty<'tcx>> {
        let tcx = self.tcx;
        let typing_env = self.typing_env();
        let iterator = tcx.get_diagnostic_item(sym::Iterator)?;
        let item = tcx.get_diagnostic_item(sym::IteratorItem)?;
        let assumed = if select_impl(tcx, typing_env, TraitRef::new(tcx, iterator, [ty])).is_some()
        {
            typing_env
        } else {
            let TyKind::Adt(_, args) = ty.kind() else {
                return None;
            };
            let mut clauses: Vec<ty::Clause<'tcx>> = args
                .types()
                .chain(std::iter::once(ty))
                .filter(|argument| matches!(argument.kind(), TyKind::Param(_)))
                .map(|parameter| TraitRef::new(tcx, iterator, [parameter]).upcast(tcx))
                .collect();
            // A value of it is made only where its impl of `Iterator` holds, as a `Filter` only
            // of a function that takes what its source gives: that impl's own bounds hold.
            clauses.extend(assumed_bounds(tcx, iterator, ty, args).unwrap_or_default());
            // Selection meets the impl's bounds normalized, as `I::Item` is what `I` gives.
            let param_env = normalize_param_env_or_error(
                tcx,
                ParamEnv::new(tcx, typing_env.param_env.caller_bounds().chain(clauses)),
                ObligationCause::dummy(),
            );
            let assumed = TypingEnv::new(param_env, typing_env.typing_mode());
            select_impl(tcx, assumed, TraitRef::new(tcx, iterator, [ty]))?;
            assumed
        };
        let projection = Ty::new_projection(tcx, IsRigid::No, item, [ty]);
        let normalized = tcx
            .try_normalize_erasing_regions(assumed, Unnormalized::new_wip(projection))
            .ok()?;
        if !yields_itself(tcx, normalized, item, ty) {
            return Some(normalized);
        }
        // A bound of the item's own on `ty`, as `Iter<T>: FusedIterator` implies `Iter<T>:
        // Iterator`, is preferred to the impl and says nothing of what it yields, so the impl
        // alone is asked. With no impl, as for a type parameter, the projection is the answer.
        let unbounded = TypingEnv::new(
            ParamEnv::new(
                tcx,
                assumed
                    .param_env
                    .caller_bounds()
                    .filter(|clause| !bounds_type(tcx, *clause, ty)),
            ),
            assumed.typing_mode(),
        );
        tcx.try_normalize_erasing_regions(unbounded, Unnormalized::new_wip(projection))
            .ok()
            .filter(|again| !yields_itself(tcx, *again, item, ty))
            .or(Some(normalized))
    }
}

impl<'tcx> Resolver<'tcx> {
    /// What the standard iterator `ty`, of kind `kind`, yields, named without `ty` itself, which a
    /// standard type's arguments cannot hold. A bound of the scope's own, as `Copied<I>: Iterator`,
    /// fixes no item, so rustc names it only as the projection of `ty`; the impls of `Copied` and
    /// `Cloned` are the only ones that can meet it, and give what the adapted iterator's items
    /// point to. `None` where nothing else names it.
    pub(in crate::resolve) fn adapter_item(&self, kind: StdType, ty: Ty<'tcx>) -> Option<Ty<'tcx>> {
        let tcx = self.tcx;
        let item = self.iterator_item(ty)?;
        let item_def = tcx.get_diagnostic_item(sym::IteratorItem)?;
        if !yields_itself(tcx, item, item_def, ty) {
            return Some(item);
        }
        if !matches!(
            kind,
            StdType::Iterated(StdIterator::Copied | StdIterator::Cloned)
        ) {
            return None;
        }
        let TyKind::Adt(_, args) = ty.kind() else {
            return None;
        };
        let adapted = self.iterator_item(args.types().next()?)?;
        if yields_itself(tcx, adapted, item_def, ty) {
            return None;
        }
        // Left as written: with what the adapted iterator yields rigid, no impl of `Deref` meets
        // it, and normalizing would ask rustc for one.
        Some(Ty::new_projection(
            tcx,
            IsRigid::No,
            tcx.lang_items().deref_target()?,
            [adapted],
        ))
    }
}

/// Whether `yielded` names what `ty` yields through `ty` itself, the projection `item` of it, which
/// resolving would resolve `ty` again to name. Normalizing erases regions, so `ty` is compared
/// with its regions erased too.
fn yields_itself<'tcx>(tcx: TyCtxt<'tcx>, yielded: Ty<'tcx>, item: DefId, ty: Ty<'tcx>) -> bool {
    let ty = tcx.erase_and_anonymize_regions(ty);
    yielded
        .walk()
        .filter_map(|part| part.as_type())
        .any(|part| {
            matches!(part.kind(), TyKind::Alias(_, alias)
            if alias.kind.try_to_projection() == Some(item)
                && alias.args.types().next().map(|self_ty| tcx.erase_and_anonymize_regions(self_ty))
                    == Some(ty))
        })
}

/// Whether `clause` is a bound on `ty` itself: a trait it implements or a projection of it, whichever
/// of the two has its regions erased.
fn bounds_type<'tcx>(tcx: TyCtxt<'tcx>, clause: ty::Clause<'tcx>, ty: Ty<'tcx>) -> bool {
    let bounded = match clause.kind().skip_binder() {
        ty::ClauseKind::Trait(predicate) => predicate.self_ty(),
        ty::ClauseKind::Projection(predicate) => predicate.self_ty(),
        ty::ClauseKind::RegionOutlives(_)
        | ty::ClauseKind::TypeOutlives(_)
        | ty::ClauseKind::ConstArgHasType(..)
        | ty::ClauseKind::WellFormed(_)
        | ty::ClauseKind::ConstEvaluatable(_)
        | ty::ClauseKind::HostEffect(_)
        | ty::ClauseKind::UnstableFeature(..) => return false,
    };
    tcx.erase_and_anonymize_regions(bounded) == tcx.erase_and_anonymize_regions(ty)
}

/// What holds wherever a value of `ty` is an iterator: the bounds of its impl of `Iterator`, where
/// one names a type within `ty` an iterator, as `Chain<Difference<T, S>, Difference<T, S>>`
/// names `Difference<T, S>`, the bounds under which that type is one in its place, so what it
/// yields is its impl's. A bound that only restates itself, as `B: Iterator<Item = A::Item>` does
/// where `A` and `B` are one type, is left out: assumed, it would be normalized by itself. `None`
/// when no impl of `Iterator` has `ty`'s type as its self type.
fn assumed_bounds<'tcx>(
    tcx: TyCtxt<'tcx>,
    iterator: DefId,
    ty: Ty<'tcx>,
    args: GenericArgsRef<'tcx>,
) -> Option<Vec<ty::Clause<'tcx>>> {
    let bounds = iterator_impl_bounds(tcx, iterator, ty, args)?;
    let mut expanded: Vec<(Ty<'tcx>, Vec<ty::Clause<'tcx>>)> = Vec::new();
    for bound in &bounds {
        let Some(ty::ClauseKind::Trait(predicate)) = bound.kind().no_bound_vars() else {
            continue;
        };
        let held = predicate.self_ty();
        // Only a type within `ty` is opened, so each step is smaller and the search ends.
        if predicate.def_id() != iterator
            || held == ty
            || !ty.walk().any(|part| part.as_type() == Some(held))
            || expanded.iter().any(|(known, _)| *known == held)
        {
            continue;
        }
        let TyKind::Adt(_, held_args) = held.kind() else {
            continue;
        };
        if let Some(under) = assumed_bounds(tcx, iterator, held, held_args) {
            expanded.push((held, under));
        }
    }
    let opened = |clause: &ty::Clause<'tcx>| {
        clause
            .kind()
            .no_bound_vars()
            .is_some_and(|kind| match kind {
                ty::ClauseKind::Trait(predicate) => expanded
                    .iter()
                    .any(|(held, _)| *held == predicate.self_ty()),
                ty::ClauseKind::Projection(projection) => expanded
                    .iter()
                    .any(|(held, _)| *held == projection.self_ty()),
                _ => false,
            })
    };
    let mut assumed: Vec<ty::Clause<'tcx>> = bounds
        .iter()
        .copied()
        .filter(|clause| !opened(clause) && !restates_itself(tcx, *clause))
        .collect();
    assumed.extend(expanded.into_iter().flat_map(|(_, under)| under));
    Some(assumed)
}

/// Whether `clause` is a projection whose value names the projection itself.
fn restates_itself<'tcx>(tcx: TyCtxt<'tcx>, clause: ty::Clause<'tcx>) -> bool {
    let Some(ty::ClauseKind::Projection(projection)) = clause.kind().no_bound_vars() else {
        return false;
    };
    let Some(value) = projection.term.as_type() else {
        return false;
    };
    let named = [IsRigid::No, IsRigid::Yes]
        .map(|rigid| projection.projection_term.to_term(tcx, rigid).as_type());
    value.walk().any(|part| {
        part.as_type()
            .is_some_and(|part| named.contains(&Some(part)))
    })
}

/// The bounds of the impl of `Iterator` whose self type is `ty`'s type at its own parameters, as
/// `ty`'s arguments put them. `None` when there is no such impl.
fn iterator_impl_bounds<'tcx>(
    tcx: TyCtxt<'tcx>,
    iterator: DefId,
    ty: Ty<'tcx>,
    args: GenericArgsRef<'tcx>,
) -> Option<Vec<ty::Clause<'tcx>>> {
    tcx.non_blanket_impls_for_ty(iterator, ty)
        .find_map(|implementation| {
            let TyKind::Adt(_, declared) = tcx
                .impl_trait_ref(implementation)
                .skip_binder()
                .self_ty()
                .kind()
            else {
                return None;
            };
            let mut placed = vec![None; tcx.generics_of(implementation).count()];
            for (declared, argument) in declared.iter().zip(args.iter()) {
                let index = match declared.kind() {
                    GenericArgKind::Type(parameter) => match parameter.kind() {
                        TyKind::Param(parameter) => parameter.index,
                        _ => return None,
                    },
                    GenericArgKind::Lifetime(region) => match region.kind() {
                        ty::ReEarlyParam(parameter) => parameter.index,
                        _ => return None,
                    },
                    GenericArgKind::Const(constant) => match constant.kind() {
                        ty::ConstKind::Param(parameter) => parameter.index,
                        _ => return None,
                    },
                };
                *placed.get_mut(usize::try_from(index).ok()?)? = Some(argument);
            }
            let placed = placed.into_iter().collect::<Option<Vec<_>>>()?;
            let instantiated = tcx
                .clauses_of(implementation)
                .instantiate(tcx, tcx.mk_args(&placed));
            Some(
                instantiated
                    .clauses
                    .into_iter()
                    .map(|clause| clause.skip_normalization())
                    .collect(),
            )
        })
}
