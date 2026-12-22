//! `Vec::clone_from`, which the standard library writes as `clone_into` of the source's elements
//! over the vector.

use rustc_middle::ty::{GenericArgsRef, Ty, TyKind};
use rustc_span::{Symbol, sym};
use rydshift_ir::expression::ExpressionKind;

use super::super::super::body::BodyResolver;
use super::super::site::{CallOperands, CallSite};
use super::{Bound, ClonedInto};

impl<'tcx> BodyResolver<'_, 'tcx> {
    /// The element of the vector `Clone::clone_from` at `generic_args` is called on, where it is
    /// called on one.
    pub(in crate::resolve::calls) fn cloned_vector(
        &self,
        generic_args: GenericArgsRef<'tcx>,
    ) -> Option<Ty<'tcx>> {
        let tcx = self.resolver.tcx;
        match generic_args.types().next()?.kind() {
            TyKind::Adt(adt, arguments) if tcx.is_diagnostic_item(sym::Vec, adt.did()) => {
                arguments.types().next()
            }
            _ => None,
        }
    }

    /// The call of `clone_from` on a vector of `element` at `site`, handed `operands`: the
    /// vector, then the one it is cloned from.
    pub(in crate::resolve::calls) fn vec_clone_from_call(
        &mut self,
        element: Ty<'tcx>,
        site: &CallSite<'tcx>,
        operands: CallOperands<'_>,
    ) -> ExpressionKind {
        let tcx = self.resolver.tcx;
        let span = site.span;
        let (Some(target_ty), Some(source_ty)) = (
            site.operands.first().copied(),
            site.operands.get(1).copied(),
        ) else {
            return self
                .unsupported_call(site, "`Clone::clone_from` of a vector without its operands")
                .kind;
        };
        let (TyKind::Ref(_, owned, _), TyKind::Ref(_, _, _)) = (target_ty.kind(), source_ty.kind())
        else {
            return self
                .unsupported_call(site, "`Clone::clone_from` of a vector of no place")
                .kind;
        };
        let owned = *owned;
        let TyKind::Adt(_, vec_args) = owned.kind() else {
            return self
                .unsupported_call(site, "`Clone::clone_from` of a vector of no place")
                .kind;
        };
        let mut resolved = self.resolved_operands(operands).into_iter();
        let (Some(target), Some(source)) = (resolved.next(), resolved.next()) else {
            return self
                .unsupported_call(site, "`Clone::clone_from` of a vector without its operands")
                .kind;
        };
        let mut statements = Vec::new();
        let target = self.let_bound(&mut statements, "target", target, span);
        let source = self.let_bound(&mut statements, "source", source, span);
        let slice = Ty::new_imm_ref(tcx, tcx.lifetimes.re_erased, Ty::new_slice(tcx, element));
        let as_slice = tcx
            .get_diagnostic_item(Symbol::intern("Vec"))
            .and_then(|vec| self.inherent_method(vec, "as_slice"));
        let elements = self.library_part(
            as_slice,
            vec_args,
            vec![(self.local_read(source, source_ty, span), source_ty)],
            slice,
            site,
        );
        let elements = self.let_bound(&mut statements, "elements", elements, span);
        let cloned = if tcx.type_is_copy_modulo_regions(self.typing_env, element) {
            ClonedInto::CopiedSlice
        } else {
            ClonedInto::ClonedSlice(element)
        };
        self.cloned_into_place(
            cloned,
            site,
            statements,
            Bound {
                local: elements,
                ty: slice,
            },
            (
                Bound {
                    local: target,
                    ty: target_ty,
                },
                owned,
            ),
        )
    }
}
