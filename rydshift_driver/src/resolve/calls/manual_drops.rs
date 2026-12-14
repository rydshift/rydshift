//! `ManuallyDrop::drop` and `ManuallyDrop::take`. Each reads the value out of the slot it is
//! handed, which Rust reads no more until it is written; `drop` then drops the value as itself.

use rustc_middle::ty::TyKind;
use rustc_span::def_id::DefId;
use rydshift_ir::call::{Call, CallItem};
use rydshift_ir::expression::{Expression, ExpressionKind};
use rydshift_ir::std_item::item::StdItem;
use rydshift_ir::std_item::mem::MemFunction;
use rydshift_ir::types::Type;

use super::super::body::BodyResolver;
use super::super::paths::std_key;
use super::site::{CallOperands, CallSite};

/// What is done with the value read out of the slot.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Read {
    Dropped,
    Taken,
}

impl<'tcx> BodyResolver<'_, 'tcx> {
    /// The call at `site` of a method of a slot nothing drops, a `ManuallyDrop` or a
    /// `MaybeUninit`.
    pub(super) fn slot_call<'operands>(
        &mut self,
        site: &CallSite<'tcx>,
        callee: DefId,
        operands: CallOperands<'operands>,
    ) -> Result<Expression, CallOperands<'operands>> {
        self.manual_drop(site, callee, operands)
            .or_else(|operands| self.uninit_slot(site, callee, operands))
    }

    /// The call at `site` of `ManuallyDrop::drop` or `ManuallyDrop::take`.
    fn manual_drop<'operands>(
        &mut self,
        site: &CallSite<'tcx>,
        callee: DefId,
        operands: CallOperands<'operands>,
    ) -> Result<Expression, CallOperands<'operands>> {
        let read = match std_key(self.resolver.tcx, callee).as_str() {
            "core::mem::manually_drop::ManuallyDrop::drop" => Read::Dropped,
            "core::mem::manually_drop::ManuallyDrop::take" => Read::Taken,
            _ => return Err(operands),
        };
        let Some(slot_ty) = site.operands.first() else {
            self.resolver.error(
                site.span,
                "rydshift: a `ManuallyDrop` read without its slot",
            );
            return Ok(self.unsupported_value(site));
        };
        let TyKind::Ref(_, wrapped, _) = slot_ty.kind() else {
            self.resolver.error(
                site.span,
                "rydshift: a `ManuallyDrop` read of what is no reference",
            );
            return Ok(self.unsupported_value(site));
        };
        let TyKind::Adt(_, arguments) = wrapped.kind() else {
            self.resolver.error(
                site.span,
                "rydshift: a `ManuallyDrop` read of what is no `ManuallyDrop`",
            );
            return Ok(self.unsupported_value(site));
        };
        let Some(held) = arguments.types().next() else {
            self.resolver.error(
                site.span,
                "rydshift: a `ManuallyDrop` read of what is no `ManuallyDrop`",
            );
            return Ok(self.unsupported_value(site));
        };
        let Some(slot) = self.resolved_operands(operands).into_iter().next() else {
            self.resolver.error(
                site.span,
                "rydshift: a `ManuallyDrop` read without its slot",
            );
            return Ok(self.unsupported_value(site));
        };
        let span = self.resolver.span(site.span);
        let call = |function: MemFunction, argument: Expression, ty: Type| Expression {
            kind: ExpressionKind::Call {
                call: Call {
                    item: CallItem::Std(StdItem::Mem(function)),
                    type_arguments: Vec::new(),
                    selected_self_ty: None,
                    const_arguments: Vec::new(),
                    proofs: Vec::new(),
                    layouts: None,
                    caller: None,
                    site: None,
                    provided: None,
                },
                arguments: vec![argument],
            },
            ty,
            span,
        };
        let read_out = Expression {
            kind: ExpressionKind::Deref(Box::new(slot)),
            ty: self.ty(*wrapped, site.span),
            span,
        };
        let value = call(
            MemFunction::ManuallyDrop,
            read_out,
            self.ty(held, site.span),
        );
        Ok(match read {
            Read::Taken => value,
            Read::Dropped => call(MemFunction::Drop, value, self.ty(site.output, site.span)),
        })
    }
}
