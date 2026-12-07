//! The folders the slots write types with: as what a slot fixes, as entries, and as the export
//! names them, in a declaration or in an expression.

use rustc_middle::ty::{self, Ty, TyCtxt, TypeFolder, TypeSuperFoldable};
use rustc_span::Symbol;

use super::{Slots, lifetime_name};

/// Writes each associated type a slot fixes, and each parameter a bound fixes, as what it is
/// fixed to.
pub(super) struct Settling<'slots, 'tcx> {
    pub(super) tcx: TyCtxt<'tcx>,
    pub(super) slots: &'slots Slots<'tcx>,
}

impl<'tcx> TypeFolder<TyCtxt<'tcx>> for Settling<'_, 'tcx> {
    fn cx(&self) -> TyCtxt<'tcx> {
        self.tcx
    }

    fn fold_ty(&mut self, ty: Ty<'tcx>) -> Ty<'tcx> {
        if let Some(fixed) = self.slots.fixed_parameter(ty) {
            return self.fold_ty(fixed);
        }
        let ty = ty.super_fold_with(self);
        if let ty::Alias(_, alias) = ty.kind()
            && let Some(associated) = alias.kind.try_to_projection()
            && let Some(place) = self.slots.place(self.tcx, alias.self_ty())
            && let Some(fixed) = self
                .slots
                .slots
                .get(place)
                .and_then(|slot| slot.fixed.get(&associated))
        {
            return self.fold_ty(*fixed);
        }
        ty
    }
}

/// Writes each slot as the entry a value of it crosses by.
pub(super) struct Entries<'slots, 'tcx> {
    pub(super) tcx: TyCtxt<'tcx>,
    pub(super) slots: &'slots Slots<'tcx>,
}

impl<'tcx> TypeFolder<TyCtxt<'tcx>> for Entries<'_, 'tcx> {
    fn cx(&self) -> TyCtxt<'tcx> {
        self.tcx
    }

    fn fold_ty(&mut self, ty: Ty<'tcx>) -> Ty<'tcx> {
        match self.slots.place(self.tcx, ty) {
            Some(_) => self.tcx.types.u64,
            None => match self.slots.fixed_parameter(ty) {
                Some(fixed) => self.fold_ty(fixed),
                None => ty.super_fold_with(self),
            },
        }
    }
}

/// Writes each slot as its proxy, outermost first, and each of the function's lifetimes by the
/// name the proxies give it.
pub(super) struct Writing<'slots, 'tcx> {
    pub(super) tcx: TyCtxt<'tcx>,
    pub(super) slots: &'slots Slots<'tcx>,
}

impl<'tcx> TypeFolder<TyCtxt<'tcx>> for Writing<'_, 'tcx> {
    fn cx(&self) -> TyCtxt<'tcx> {
        self.tcx
    }

    fn fold_ty(&mut self, ty: Ty<'tcx>) -> Ty<'tcx> {
        match self.slots.place(self.tcx, ty) {
            // A parameter's name is what it prints as, so the proxy's is written as one.
            Some(place) => {
                Ty::new_param(self.tcx, u32::MAX, Symbol::intern(&self.slots.proxy(place)))
            }
            None => match self.slots.fixed_parameter(ty) {
                Some(fixed) => self.fold_ty(fixed),
                None => ty.super_fold_with(self),
            },
        }
    }

    fn fold_region(&mut self, region: ty::Region<'tcx>) -> ty::Region<'tcx> {
        if let ty::ReEarlyParam(parameter) = region.kind()
            && let Some(place) = self
                .slots
                .lifetimes
                .iter()
                .position(|(index, name)| *index == parameter.index && *name == parameter.name)
        {
            return ty::Region::new_early_param(
                self.tcx,
                ty::EarlyParamRegion {
                    index: parameter.index,
                    name: Symbol::intern(&lifetime_name(place)),
                },
            );
        }
        region
    }
}

/// Writes each slot as its proxy as an expression names it, rustc inferring its lifetimes.
pub(super) struct Inferring<'slots, 'tcx> {
    pub(super) tcx: TyCtxt<'tcx>,
    pub(super) slots: &'slots Slots<'tcx>,
}

impl<'tcx> TypeFolder<TyCtxt<'tcx>> for Inferring<'_, 'tcx> {
    fn cx(&self) -> TyCtxt<'tcx> {
        self.tcx
    }

    fn fold_ty(&mut self, ty: Ty<'tcx>) -> Ty<'tcx> {
        match self.slots.place(self.tcx, ty) {
            Some(place) => Ty::new_param(
                self.tcx,
                u32::MAX,
                Symbol::intern(&self.slots.proxy_inferred(place)),
            ),
            None => match self.slots.fixed_parameter(ty) {
                Some(fixed) => self.fold_ty(fixed),
                None => ty.super_fold_with(self),
            },
        }
    }
}
