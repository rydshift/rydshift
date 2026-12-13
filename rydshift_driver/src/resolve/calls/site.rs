//! What a call is resolved from: a call in the THIR, or a function used as a value, whose call
//! the closure that stands for it makes with its parameters.

use rustc_middle::thir::{ExprId, ExprKind};
use rustc_middle::ty::Ty;
use rustc_span::Span;
use rydshift_ir::expression::{Expression, ExpressionKind, Literal};

use super::super::body::BodyResolver;

/// Where a call is, what it gives, and the types of what it is handed.
#[derive(Clone)]
pub(in crate::resolve) struct CallSite<'tcx> {
    pub span: Span,
    /// The span of the function operand, which rustc uses as a tracked caller's location.
    pub fn_span: Span,
    /// The type the call gives.
    pub output: Ty<'tcx>,
    /// The type of each operand, as it is handed over.
    pub operands: Vec<Ty<'tcx>>,
    /// The type of each operand under the borrows and coercions around it: what a call in the
    /// THIR borrows in place, and what a function value is handed otherwise.
    pub underlying: Vec<Ty<'tcx>>,
    /// The call in the THIR, where there is one.
    pub thir: Option<ExprId>,
}

/// The operands of a call: those of a call in the THIR, to resolve, or resolved already.
pub(in crate::resolve) enum CallOperands<'a> {
    Thir(&'a [ExprId]),
    Resolved(Vec<Expression>),
}

impl<'tcx> BodyResolver<'_, 'tcx> {
    /// The site of the call `id`, handed `args`.
    pub(in crate::resolve) fn thir_call_site(
        &self,
        id: ExprId,
        args: &[ExprId],
        fn_span: Span,
    ) -> CallSite<'tcx> {
        CallSite {
            span: self.thir[id].span,
            fn_span,
            output: self.thir[id].ty,
            operands: args
                .iter()
                .map(|argument| self.thir[*argument].ty)
                .collect(),
            underlying: args
                .iter()
                .map(|argument| self.underlying_type(*argument))
                .collect(),
            thir: Some(id),
        }
    }

    /// The type of `argument` under the borrows and coercions around it.
    fn underlying_type(&self, mut argument: ExprId) -> Ty<'tcx> {
        loop {
            match &self.thir[argument].kind {
                ExprKind::Scope { value, .. }
                | ExprKind::Borrow { arg: value, .. }
                | ExprKind::Deref { arg: value }
                | ExprKind::PointerCoercion { source: value, .. } => argument = *value,
                _ => return self.thir[argument].ty,
            }
        }
    }

    /// The operands, resolved.
    pub(in crate::resolve) fn resolved_operands(
        &mut self,
        operands: CallOperands<'_>,
    ) -> Vec<Expression> {
        match operands {
            CallOperands::Thir(args) => args.iter().map(|argument| self.expr(*argument)).collect(),
            CallOperands::Resolved(resolved) => resolved,
        }
    }

    /// Reports that what is called at `site` is not supported, and stands for its value.
    pub(in crate::resolve) fn unsupported_call(
        &mut self,
        site: &CallSite<'tcx>,
        what: &str,
    ) -> Expression {
        self.resolver
            .error(site.span, format!("rydshift: {what} is not supported"));
        self.unsupported_value(site)
    }

    /// What stands for the value of the call at `site`, once its failure is reported.
    pub(in crate::resolve) fn unsupported_value(&self, site: &CallSite<'tcx>) -> Expression {
        Expression {
            kind: ExpressionKind::Literal(Literal::Unit),
            ty: self.ty(site.output, site.span),
            span: self.resolver.span(site.span),
        }
    }
}
