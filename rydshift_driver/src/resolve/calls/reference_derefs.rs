//! `Deref` and `DerefMut` of a reference, called by name: what the standard library's own impl
//! reads, the reference its receiver refers to.

use rustc_hir::def_id::DefId;
use rustc_middle::ty::{GenericArgsRef, TyKind};
use rydshift_ir::expression::{Expression, ExpressionKind};

use super::super::body::BodyResolver;
use super::site::{CallOperands, CallSite};

impl<'tcx> BodyResolver<'_, 'tcx> {
    /// The call at `site` of `def_id` at `generic_args` as the dereference of a reference, where it
    /// is one, or `operands` again.
    pub(super) fn reference_deref<'operands>(
        &mut self,
        site: &CallSite<'tcx>,
        def_id: DefId,
        generic_args: GenericArgsRef<'tcx>,
        operands: CallOperands<'operands>,
    ) -> Result<Expression, CallOperands<'operands>> {
        let tcx = self.resolver.tcx;
        let lang = tcx.lang_items();
        let of_trait = tcx.trait_of_assoc(def_id);
        let mutable = of_trait == lang.deref_mut_trait();
        if of_trait.is_none() || (!mutable && of_trait != lang.deref_trait()) {
            return Err(operands);
        }
        let Some(reference) = generic_args.types().next().filter(|ty| ty.is_ref()) else {
            return Err(operands);
        };
        let TyKind::Ref(_, referred, _) = reference.kind() else {
            return Err(operands);
        };
        let mut operands = self.resolved_operands(operands).into_iter();
        let Some(receiver) = operands.next() else {
            self.resolver.error(
                site.span,
                "rydshift: the `deref` of a reference without its receiver",
            );
            return Ok(self.unsupported_value(site));
        };
        let span = self.resolver.span(site.span);
        let held = Expression {
            kind: ExpressionKind::Deref(Box::new(receiver)),
            ty: self.ty(reference, site.span),
            span,
        };
        let kind = if reference.is_mutable_ptr() {
            ExpressionKind::Borrow {
                mutable,
                place: Box::new(Expression {
                    kind: ExpressionKind::Deref(Box::new(held)),
                    ty: self.ty(*referred, site.span),
                    span,
                }),
            }
        } else {
            ExpressionKind::Copy {
                operand: Box::new(held),
                bound_parts: Vec::new(),
            }
        };
        Ok(Expression {
            kind,
            ty: self.ty(site.output, site.span),
            span,
        })
    }
}
