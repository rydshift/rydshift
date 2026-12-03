//! A signature's types with each projection they name normalized where the function is declared,
//! the regions around those kept: whether a borrow is `'static` decides how it crosses.

use rustc_hir::def_id::LocalDefId;
use rustc_middle::ty::{
    Ty, TyCtxt, TyKind, TypeFoldable, TypeFolder, TypeSuperFoldable, TypingEnv, Unnormalized,
};

/// `ty` with each projection in it normalized in the typing environment of `def`.
pub(super) fn normalized<'tcx>(tcx: TyCtxt<'tcx>, def: LocalDefId, ty: Ty<'tcx>) -> Ty<'tcx> {
    ty.fold_with(&mut Normalizing {
        tcx,
        env: TypingEnv::post_analysis(tcx, def),
    })
}

struct Normalizing<'tcx> {
    tcx: TyCtxt<'tcx>,
    env: TypingEnv<'tcx>,
}

impl<'tcx> TypeFolder<TyCtxt<'tcx>> for Normalizing<'tcx> {
    fn cx(&self) -> TyCtxt<'tcx> {
        self.tcx
    }

    fn fold_ty(&mut self, ty: Ty<'tcx>) -> Ty<'tcx> {
        if let TyKind::Alias(..) = ty.kind() {
            // One the function's bounds do not settle is kept, and refused as it is.
            if let Ok(normalized) = self
                .tcx
                .try_normalize_erasing_regions(self.env, Unnormalized::new_wip(ty))
            {
                return normalized;
            }
        }
        ty.super_fold_with(self)
    }
}
