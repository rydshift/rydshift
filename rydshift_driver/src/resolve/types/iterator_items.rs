//! What an iterator type yields, under what it is an iterator where only its impl says.

use rustc_hir::def_id::DefId;
use rustc_middle::traits::ObligationCause;
use rustc_middle::ty::{
    self, GenericArgKind, GenericArgsRef, IsRigid, ParamEnv, TraitRef, Ty, TyCtxt, TyKind,
    TypingEnv, Unnormalized, Upcast,
};
use rustc_span::sym;
use rustc_trait_selection::traits::normalize_param_env_or_error;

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
            clauses.extend(iterator_impl_bounds(tcx, iterator, ty, args));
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
        tcx.try_normalize_erasing_regions(assumed, Unnormalized::new_wip(projection))
            .ok()
    }
}

/// The bounds of the impl of `Iterator` whose self type is `ty`'s type at its own parameters, as
/// `ty`'s arguments put them: what holds wherever a value of `ty` is an iterator.
fn iterator_impl_bounds<'tcx>(
    tcx: TyCtxt<'tcx>,
    iterator: DefId,
    ty: Ty<'tcx>,
    args: GenericArgsRef<'tcx>,
) -> Vec<ty::Clause<'tcx>> {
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
        .unwrap_or_default()
}
