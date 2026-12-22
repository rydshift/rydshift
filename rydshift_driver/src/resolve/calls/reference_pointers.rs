//! `ptr::from_ref` and `ptr::from_mut`: the reference as a raw pointer, as `r as *const T` and
//! `&raw const *r` make one.

use rustc_middle::mir::BorrowKind;
use rustc_middle::thir::ExprKind;
use rustc_span::def_id::DefId;
use rydshift_ir::coercion::CoercionKind;
use rydshift_ir::expression::{Expression, ExpressionKind};

use super::super::body::BodyResolver;
use super::super::paths::std_key;
use super::site::{CallOperands, CallSite};

/// The functions that make a reference a raw pointer, which the driver writes as the coercion.
pub(in crate::resolve) const REFERENCE_POINTERS: [&str; 2] =
    ["core::ptr::from_ref", "core::ptr::from_mut"];

impl<'tcx> BodyResolver<'_, 'tcx> {
    /// The call at `site` of `ptr::from_ref` or `ptr::from_mut`.
    pub(super) fn reference_pointer<'operands>(
        &mut self,
        site: &CallSite<'tcx>,
        callee: DefId,
        operands: CallOperands<'operands>,
    ) -> Result<Expression, CallOperands<'operands>> {
        if !REFERENCE_POINTERS.contains(&std_key(self.resolver.tcx, callee).as_str()) {
            return Err(operands);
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
}
