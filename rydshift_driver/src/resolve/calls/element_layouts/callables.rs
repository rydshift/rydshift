//! How the elements lie of each slice a `Cow` borrows in what a callable a call hands gives:
//! generic code that calls it places what the `Cow` lends as it places one it is handed.

use rustc_hir::def_id::DefId;
use rustc_middle::ty::{EarlyBinder, GenericArgsRef, Instance, InstanceKind, Ty};

use crate::resolve::body::BodyResolver;
use crate::resolve::calls::site::CallSite;
use crate::resolve::selection::revealed;

impl<'tcx> BodyResolver<'_, 'tcx> {
    /// Records those rows of each operand of the call of `def_id` at `generic_args` and `site` the
    /// callee takes as a type parameter it bounds by a function trait. A trait's method is the
    /// impl's it dispatches to, whose own bound says what the receiver gives.
    pub(in crate::resolve::calls) fn record_callable_rows(
        &mut self,
        def_id: DefId,
        generic_args: GenericArgsRef<'tcx>,
        site: &CallSite<'tcx>,
    ) {
        let tcx = self.resolver.tcx;
        if !self.resolver.makes_addresses() || !tcx.def_kind(def_id).is_fn_like() {
            return;
        }
        let dispatched = tcx.trait_of_assoc(def_id).and_then(|_| {
            Instance::try_resolve(tcx, self.typing_env, def_id, revealed(tcx, generic_args))
                .ok()
                .flatten()
        });
        let (callee, arguments) = match dispatched {
            Some(Instance {
                def: InstanceKind::Item(target),
                args,
            }) if tcx.impl_of_assoc(target).is_some() => (target, args),
            Some(_) | None => (def_id, generic_args),
        };
        let given: Vec<(Ty<'tcx>, Ty<'tcx>)> = tcx
            .param_env(callee)
            .caller_bounds()
            .filter_map(|clause| {
                let bound =
                    tcx.instantiate_bound_regions_with_erased(clause.as_projection_clause()?);
                (tcx.lang_items().fn_once_output() == Some(bound.def_id()))
                    .then(|| Some((bound.self_ty(), bound.term.as_type()?)))
                    .flatten()
            })
            .collect();
        if given.is_empty() {
            return;
        }
        let signature = tcx
            .fn_sig(callee)
            .instantiate_identity()
            .skip_normalization()
            .skip_binder();
        for (position, taken) in signature.inputs().iter().enumerate() {
            let taken = taken.peel_refs();
            for (_, output) in given.iter().filter(|(callable, _)| *callable == taken) {
                let made = EarlyBinder::bind(tcx, *output)
                    .instantiate(tcx, arguments)
                    .skip_normalization();
                self.record_nested_rows(position, (*output, made), site.span);
            }
        }
    }
}
