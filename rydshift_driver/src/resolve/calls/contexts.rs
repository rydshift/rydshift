//! What a call of the standard library's is handed beside what the program writes.

use rustc_hir::def_id::DefId;
use rustc_middle::ty::{GenericArgsRef, Ty};
use rydshift_ir::call::{Call, CallItem};
use rydshift_ir::expression::{Expression, ExpressionKind, Literal};
use rydshift_ir::std_item::future::FutureFunction;
use rydshift_ir::std_item::item::StdItem;
use rydshift_ir::types::Type;

use super::super::body::BodyResolver;
use super::site::{CallOperands, CallSite};

impl<'tcx> BodyResolver<'_, 'tcx> {
    /// The call of `item`, of the standard library's, with the impls, the layouts and the
    /// arguments it is handed.
    pub(super) fn std_call(
        &mut self,
        item: StdItem,
        def_id: DefId,
        generic_args: GenericArgsRef<'tcx>,
        site: &CallSite<'tcx>,
        operands: CallOperands<'_>,
    ) -> ExpressionKind {
        let span = site.span;
        self.record_element_layout(item, site);
        self.record_generic_operands(def_id, generic_args, site);
        ExpressionKind::Call {
            call: Call {
                item: CallItem::Std(item),
                type_arguments: Vec::new(),
                selected_self_ty: None,
                const_arguments: Vec::new(),
                proofs: self.std_impls(item, def_id, generic_args, site),
                layouts: self
                    .std_layouts(item, generic_args, span)
                    .or_else(|| self.requirement_site(def_id, generic_args, span)),
                caller: None,
                site: None,
                provided: None,
            },
            arguments: self.std_item_arguments(item, def_id, generic_args, site, operands),
        }
    }

    /// The arguments of a call of `item`: those of `std_arguments`, and of `Context::ext` the
    /// `()` that a context built with no data of the program's gives, as `&mut dyn Any`. Rust
    /// keeps that `()` in the context; it holds nothing, so one of the call's own is the same.
    pub(super) fn std_item_arguments(
        &mut self,
        item: StdItem,
        def_id: DefId,
        generic_args: GenericArgsRef<'tcx>,
        site: &CallSite<'tcx>,
        operands: CallOperands<'_>,
    ) -> Vec<Expression> {
        let mut arguments = self.std_arguments(def_id, generic_args, site, operands);
        if item == StdItem::Future(FutureFunction::ContextExt) {
            arguments.push(self.unit_object(site));
        }
        arguments
    }

    /// A `()` of its own made the `&mut dyn Any` that `site` gives, as a coercion of the
    /// program's would make it.
    fn unit_object(&mut self, site: &CallSite<'tcx>) -> Expression {
        let tcx = self.resolver.tcx;
        let span = site.span;
        let borrowed = Ty::new_mut_ref(tcx, tcx.lifetimes.re_erased, tcx.types.unit);
        let at = self.resolver.span(span);
        let unit = Expression {
            kind: ExpressionKind::Literal(Literal::Unit),
            ty: Type::Unit,
            span: at,
        };
        let lent = Expression {
            kind: ExpressionKind::Borrow {
                mutable: true,
                place: Box::new(unit),
            },
            ty: self.ty(borrowed, span),
            span: at,
        };
        Expression {
            kind: ExpressionKind::Coerce {
                kind: self.trait_object_coercion(borrowed, site.output, span),
                operand: Box::new(lent),
            },
            ty: self.ty(site.output, span),
            span: at,
        }
    }
}
