//! `to_int_unchecked` of a float. It is defined only for a value whose truncation toward zero is
//! in the integer's range, and of such a value it gives what `as` gives, so it is that cast.

use rustc_span::def_id::DefId;
use rydshift_ir::expression::{Expression, ExpressionKind};

use super::super::body::BodyResolver;
use super::super::paths::std_key;
use super::site::{CallOperands, CallSite};

/// The keys of each float's `to_int_unchecked`, which name the float it is a method of.
const UNCHECKED: [&str; 4] = [
    "core::num::f16::to_int_unchecked",
    "core::num::f32::to_int_unchecked",
    "core::num::f64::to_int_unchecked",
    "core::num::f128::to_int_unchecked",
];

impl<'tcx> BodyResolver<'_, 'tcx> {
    /// The call at `site` of `callee`, where `callee` is a float's `to_int_unchecked`: the cast of
    /// its float to the integer it gives.
    pub(super) fn unchecked_float_cast<'operands>(
        &mut self,
        site: &CallSite<'tcx>,
        callee: DefId,
        operands: CallOperands<'operands>,
    ) -> Result<Expression, CallOperands<'operands>> {
        if !UNCHECKED.contains(&std_key(self.resolver.tcx, callee).as_str()) {
            return Err(operands);
        }
        let Some(float) = self.resolved_operands(operands).into_iter().next() else {
            self.resolver.error(
                site.span,
                "rydshift: a float's `to_int_unchecked` without the float",
            );
            return Ok(self.unsupported_value(site));
        };
        Ok(Expression {
            kind: ExpressionKind::Cast(Box::new(float)),
            ty: self.ty(site.output, site.span),
            span: self.resolver.span(site.span),
        })
    }
}
