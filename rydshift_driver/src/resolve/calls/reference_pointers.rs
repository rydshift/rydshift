//! `ptr::from_ref` and `ptr::from_mut`: the reference as a raw pointer, as `r as *const T` and
//! `&raw const *r` make one; and `Box::into_raw`, the pointer of what the box held, leaked.

use rustc_middle::mir::BorrowKind;
use rustc_middle::thir::ExprKind;
use rustc_span::def_id::DefId;
use rydshift_ir::call::Call;
use rydshift_ir::coercion::CoercionKind;
use rydshift_ir::expression::{Expression, ExpressionKind};
use rydshift_ir::std_item::item::StdItem;
use rydshift_ir::std_item::vec::VecFunction;
use rydshift_ir::types::Type;

use super::super::body::BodyResolver;
use super::super::paths::std_key;
use super::site::{CallOperands, CallSite};

/// The functions that make a reference a raw pointer, which the driver writes as the coercion.
pub(in crate::resolve) const REFERENCE_POINTERS: [&str; 3] =
    ["core::ptr::from_ref", "core::ptr::from_mut", BOX_INTO_RAW];

/// `Box::into_raw`, which is `ptr::from_mut(Box::leak(boxed))`: what the box held, where it lies.
const BOX_INTO_RAW: &str = "alloc::boxed::Box::into_raw";

impl<'tcx> BodyResolver<'_, 'tcx> {
    /// The call at `site` of `ptr::from_ref`, `ptr::from_mut` or `Box::into_raw`.
    pub(super) fn reference_pointer<'operands>(
        &mut self,
        site: &CallSite<'tcx>,
        callee: DefId,
        operands: CallOperands<'operands>,
    ) -> Result<Expression, CallOperands<'operands>> {
        let path = std_key(self.resolver.tcx, callee);
        if !REFERENCE_POINTERS.contains(&path.as_str()) {
            return Err(operands);
        }
        if path == BOX_INTO_RAW {
            return Ok(self.box_into_raw(site, operands));
        }
        // A borrow written as the argument makes the pointer of its place, which lies where a
        // raw borrow of it does.
        let within = match &operands {
            CallOperands::Thir([argument]) => match &self.thir[self.strip_scopes(*argument)].kind {
                ExprKind::Borrow { arg, borrow_kind } => {
                    self.note_sliced(*arg, matches!(borrow_kind, BorrowKind::Mut { .. }));
                    self.within(*arg)
                }
                _ => None,
            },
            CallOperands::Thir(_) | CallOperands::Resolved(_) => None,
        };
        let Some(reference) = self.resolved_operands(operands).into_iter().next() else {
            self.resolver
                .error(site.span, "rydshift: a raw pointer made of no reference");
            return Ok(self.unsupported_value(site));
        };
        Ok(Expression {
            kind: ExpressionKind::Coerce {
                kind: CoercionKind::ReferencePointer { within },
                operand: Box::new(reference),
            },
            ty: self.ty(site.output, site.span),
            span: self.resolver.span(site.span),
        })
    }

    /// `Box::into_raw(boxed)` at `site`: the box leaked, as `Box::leak` gives what it held for
    /// good, and the reference made a raw pointer.
    fn box_into_raw(&mut self, site: &CallSite<'tcx>, operands: CallOperands<'_>) -> Expression {
        let Some(boxed) = self.resolved_operands(operands).into_iter().next() else {
            self.resolver
                .error(site.span, "rydshift: `Box::into_raw` without its box");
            return self.unsupported_value(site);
        };
        let span = self.resolver.span(site.span);
        let pointer = self.ty(site.output, site.span);
        let Type::RawPointer { pointee, .. } = &pointer else {
            self.resolver
                .error(site.span, "rydshift: `Box::into_raw` of no raw pointer");
            return self.unsupported_value(site);
        };
        let leaked = Expression {
            ty: Type::Reference {
                mutable: true,
                pointee: pointee.clone(),
            },
            kind: ExpressionKind::Call {
                call: Call::std(StdItem::Vec(VecFunction::BoxLeak)),
                arguments: vec![boxed],
            },
            span,
        };
        Expression {
            kind: ExpressionKind::Coerce {
                kind: CoercionKind::ReferencePointer { within: None },
                operand: Box::new(leaked),
            },
            ty: pointer,
            span,
        }
    }
}
