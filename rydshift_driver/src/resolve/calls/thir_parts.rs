//! What a call reads of the THIR around it: a place where nothing resolved stands, the value
//! under a scope, the receiver under its borrows and coercions, and what a container holds.

use rustc_middle::thir::{ExprId, ExprKind};
use rustc_middle::ty::{Ty, TyKind};
use rydshift_ir::expression::{Expression, ExpressionKind, Literal};

use super::super::body::BodyResolver;
use super::CallSite;

impl<'tcx> BodyResolver<'_, 'tcx> {
    pub(in crate::resolve) fn unresolved_expression(&self, id: ExprId) -> Expression {
        let expression = &self.thir[id];
        Expression {
            kind: ExpressionKind::Literal(Literal::Unit),
            ty: self.ty(expression.ty, expression.span),
            span: self.resolver.span(expression.span),
        }
    }

    pub(in crate::resolve) fn strip_scopes(&self, mut id: ExprId) -> ExprId {
        while let ExprKind::Scope { value, .. } = &self.thir[id].kind {
            id = *value;
        }
        id
    }

    /// The type of the call's receiver, under the borrows and coercions around it.
    pub(in crate::resolve::calls) fn call_argument_source_type(
        &self,
        site: &CallSite<'tcx>,
    ) -> Option<Ty<'tcx>> {
        site.underlying.first().copied()
    }

    pub(in crate::resolve::calls) fn container_element(&self, ty: Ty<'tcx>) -> Option<Ty<'tcx>> {
        match ty.peel_refs().kind() {
            TyKind::Adt(_, arguments) => arguments.types().next(),
            _ => None,
        }
    }
}
