//! What a body reaches of trait impls: the method a call of a trait's selects, the bounds of
//! what it calls, and the traits of the trait objects it makes.

use rustc_hir::def_id::DefId;
use rustc_middle::ty::fast_reject::{TreatParams, simplify_type};
use rustc_middle::ty::{EarlyBinder, GenericArgsRef, Instance, InstanceKind, TraitRef, Ty, TyKind};

use super::BodyScan;
use crate::resolve::classify::implied::implied;
use crate::resolve::selection::revealed;

impl<'tcx> BodyScan<'_, 'tcx> {
    /// The function that naming the function `ty` is the type of reaches, at the arguments it
    /// is reached at: the function itself, or the method of the impl a trait's method selects
    /// where the body's types select one.
    pub(super) fn callee(&self, ty: Ty<'tcx>) -> Option<(DefId, GenericArgsRef<'tcx>)> {
        let TyKind::FnDef(function, arguments) = ty.kind() else {
            return None;
        };
        Some(self.selected(*function, revealed(self.tcx, arguments.skip_binder())))
    }

    /// The function a call of `function` at `arguments` reaches: itself, or the method of the
    /// impl a trait's method selects where the arguments select one.
    pub(super) fn selected(
        &self,
        function: DefId,
        arguments: GenericArgsRef<'tcx>,
    ) -> (DefId, GenericArgsRef<'tcx>) {
        if self.tcx.trait_of_assoc(function).is_none() {
            return (function, arguments);
        }
        // An error resolving it is one rustc has reported, and the trait's method stands.
        let selected = Instance::try_resolve(self.tcx, self.typing_env, function, arguments)
            .ok()
            .flatten();
        match selected {
            Some(Instance {
                def: InstanceKind::Item(target),
                args,
            }) => (target, args),
            Some(_) | None => (function, arguments),
        }
    }

    pub(super) fn bounds(&mut self, function: DefId, arguments: GenericArgsRef<'tcx>) {
        if !self.need_bounds {
            return;
        }
        let tcx = self.tcx;
        for clause in tcx.param_env(function).caller_bounds() {
            let Some(bound) = EarlyBinder::bind(tcx, clause)
                .instantiate(tcx, arguments)
                .skip_normalization()
                .as_trait_clause()
            else {
                continue;
            };
            self.bound(tcx.instantiate_bound_regions_with_erased(bound).trait_ref);
        }
    }

    pub(super) fn bound(&mut self, bound: TraitRef<'tcx>) {
        if !self.need_bounds || !self.seen_bounds.insert(bound) {
            return;
        }
        for required in implied(self.resolver, self.typing_env, bound) {
            if let Some(simplified) = simplify_type(
                self.tcx,
                required.self_ty(),
                TreatParams::InstantiateWithInfer,
            ) && self.seen_bound_keys.insert((required.def_id, simplified))
            {
                self.scanned.bounds.push((required.def_id, simplified));
            }
        }
    }

    /// Records the traits of the trait object that `source` is made into as `target`, and the
    /// traits those require: the impls of each for the type behind `source` are reached through
    /// the object's vtable.
    pub(super) fn made_object(&mut self, source: Ty<'tcx>, target: Ty<'tcx>) {
        let (mut source, mut target) = (source, target);
        loop {
            match (source.kind(), target.kind()) {
                (TyKind::Ref(_, behind, _), TyKind::Ref(_, object, _))
                | (TyKind::RawPtr(behind, _), TyKind::RawPtr(object, _)) => {
                    (source, target) = (*behind, *object);
                }
                (TyKind::Adt(held, behind), TyKind::Adt(holder, object))
                    if held.did() == holder.did() =>
                {
                    let (Some(behind), Some(object)) =
                        (behind.types().next(), object.types().next())
                    else {
                        return;
                    };
                    (source, target) = (behind, object);
                }
                (TyKind::Dynamic(..), _) => return,
                (_, TyKind::Dynamic(traits, ..)) => {
                    let Some(principal) = traits.principal() else {
                        return;
                    };
                    let principal = principal.with_self_ty(self.tcx, source);
                    self.bound(self.tcx.instantiate_bound_regions_with_erased(principal));
                    return;
                }
                _ => return,
            }
        }
    }
}
