//! A trait object as a type parameter that a struct of the crate holds in a generic signature.

use rustc_hir::def::DefKind;
use rustc_hir::def_id::DefId;
use rustc_middle::ty::{GenericArgKind, GenericArgsRef, Ty, TyKind};

use crate::resolve::body::BodyResolver;

impl<'tcx> BodyResolver<'_, 'tcx> {
    /// Rejects a call of `def_id` at `generic_args` that makes a type parameter a trait object
    /// where the callee's signature holds that parameter in a struct of the crate. A struct that
    /// holds a trait object is the pair of the struct and the vtable, and generic code reads the
    /// struct's fields as its own.
    pub(super) fn refuse_held_objects(
        &self,
        def_id: DefId,
        generic_args: GenericArgsRef<'tcx>,
        span: rustc_span::Span,
    ) {
        let tcx = self.resolver.tcx;
        // A generic constant is called as a function of no parameters that gives its type.
        let named: Vec<Ty<'tcx>> = if tcx.def_kind(def_id) == DefKind::Const {
            vec![
                tcx.type_of(def_id)
                    .instantiate_identity()
                    .skip_normalization(),
            ]
        } else {
            let signature = tcx.fn_sig(def_id).instantiate_identity().skip_binder();
            signature.inputs_and_output.iter().collect()
        };
        let held = named
            .iter()
            .flat_map(|ty| ty.walk())
            .filter_map(|argument| match argument.kind() {
                GenericArgKind::Type(ty) => Some(ty),
                GenericArgKind::Lifetime(_) | GenericArgKind::Const(_) => None,
            })
            .filter_map(|ty| match ty.kind() {
                TyKind::Adt(adt, arguments)
                    if adt.is_struct() && self.resolver.is_user(adt.did()) =>
                {
                    Some(*arguments)
                }
                _ => None,
            })
            .flat_map(|arguments| arguments.types())
            .find(|argument| match argument.kind() {
                TyKind::Param(parameter) => {
                    self.holds_object(generic_args.type_at(parameter.index as usize))
                }
                _ => false,
            });
        if let Some(parameter) = held {
            self.resolver.error(
                span,
                format!(
                    "rydshift: a trait object as `{parameter}` of `{}`, which holds it in a struct, is not supported",
                    tcx.def_path_str(def_id)
                ),
            );
        }
    }

    /// Whether `ty` is a trait object, or a struct of the crate unsized by one it holds.
    fn holds_object(&self, ty: Ty<'tcx>) -> bool {
        ty.is_trait()
            || matches!(ty.kind(), TyKind::Adt(adt, _) if self.resolver.is_user(adt.did()))
                && !ty.is_sized(self.resolver.tcx, self.typing_env)
    }
}
