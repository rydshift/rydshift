//! A signature's types with each projection they name normalized where the function is declared, and
//! a field's where the value that holds it is made,
//! the regions around those kept: whether a borrow is `'static` decides how it crosses.

use rustc_hir::def_id::LocalDefId;
use rustc_middle::ty::{
    FieldDef, GenericArgsRef, Ty, TyCtxt, TyKind, TypeFoldable, TypeFolder, TypeSuperFoldable,
    TypeVisitableExt, TypingEnv, Unnormalized,
};

/// `ty` with each projection in it normalized in the typing environment of `def`.
pub(super) fn normalized<'tcx>(tcx: TyCtxt<'tcx>, def: LocalDefId, ty: Ty<'tcx>) -> Ty<'tcx> {
    ty.fold_with(&mut Normalizing {
        tcx,
        env: TypingEnv::post_analysis(tcx, def),
    })
}

/// The type of `field` where the type that declares it is at `arguments`, with each associated type
/// it names the one those give it. One of a parameter no caller has settled stays.
pub(super) fn field_type<'tcx>(
    tcx: TyCtxt<'tcx>,
    field: &FieldDef,
    arguments: GenericArgsRef<'tcx>,
) -> Ty<'tcx> {
    let ty = field.ty(tcx, arguments).skip_normalization();
    if ty.has_param() || !ty.has_aliases() {
        return ty;
    }
    ty.fold_with(&mut Normalizing {
        tcx,
        env: TypingEnv::fully_monomorphized(),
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
