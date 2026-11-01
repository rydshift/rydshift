//! Deref patterns: what a value's `Deref` gives, matched in place of the value.

use rustc_attr_ir::LangItem;
use rustc_hir::Mutability;
use rustc_middle::thir::{DerefPatBorrowMode, Pat};
use rustc_middle::ty::Ty;
use rustc_span::sym;
use rydshift_ir::expression::{Expression, ExpressionKind};
use rydshift_ir::pattern::{Pattern, ReferenceMutability};

use super::BodyResolver;
use crate::resolve::calls::{CallOperands, CallSite};

impl<'tcx> BodyResolver<'_, 'tcx> {
    /// `deref!(subpattern)` on `pattern`'s value. A box is the value it holds, and moves out of
    /// it as that value does; any other type is borrowed and handed to its `deref`, or to its
    /// `deref_mut` where the pattern binds by mutable reference.
    pub(super) fn deref_pattern(
        &mut self,
        pattern: &Pat<'tcx>,
        subpattern: &Pat<'tcx>,
        borrow: DerefPatBorrowMode,
    ) -> Pattern {
        let mutability = match borrow {
            DerefPatBorrowMode::Box => return self.pattern(subpattern),
            DerefPatBorrowMode::Borrow(mutability) => mutability,
        };
        let tcx = self.resolver.tcx;
        let (trait_item, method_name, reference) = match mutability {
            Mutability::Not => (LangItem::Deref, sym::deref, ReferenceMutability::Shared),
            Mutability::Mut => (
                LangItem::DerefMut,
                sym::deref_mut,
                ReferenceMutability::Mutable,
            ),
        };
        let Some(method) = tcx.lang_items().get(trait_item).and_then(|trait_def| {
            tcx.associated_item_def_ids(trait_def)
                .iter()
                .copied()
                .find(|item| tcx.item_name(*item) == method_name)
        }) else {
            self.resolver.error(
                pattern.span,
                "rydshift: the standard library has no method of `Deref` for a deref pattern",
            );
            return Pattern::Wildcard;
        };
        let operand_ty = Ty::new_ref(tcx, tcx.lifetimes.re_erased, pattern.ty, mutability);
        let operand_type = self.ty(operand_ty, pattern.span);
        let operand = self.declare(None, "derefed", operand_type.clone(), false, pattern.span);
        let site = CallSite {
            span: pattern.span,
            fn_span: pattern.span,
            output: Ty::new_ref(tcx, tcx.lifetimes.re_erased, subpattern.ty, mutability),
            operands: vec![operand_ty],
            underlying: vec![operand_ty],
            thir: None,
        };
        let call = self.call_item(
            &site,
            method,
            tcx.mk_args(&[pattern.ty.into()]),
            CallOperands::Resolved(vec![Expression {
                kind: ExpressionKind::Local(operand),
                ty: operand_type,
                span: self.resolver.span(pattern.span),
            }]),
        );
        Pattern::DerefCall {
            operand,
            call: Box::new(call),
            mutability: reference,
            target: self.ty(subpattern.ty, subpattern.span),
            pattern: Box::new(self.pattern(subpattern)),
        }
    }
}
