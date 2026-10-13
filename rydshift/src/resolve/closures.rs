//! Closure bodies and their capture bindings.

use rustc_middle::thir::{ClosureExpr, ExprId, LocalVarId};
use rustc_middle::ty::{UpvarArgs, UpvarCapture};

use super::body::BodyResolver;
use crate::ir::expression::{ClosureKind, Expression, ExpressionKind};

impl<'tcx> BodyResolver<'_, 'tcx> {
    pub fn closure(&mut self, id: ExprId, closure: &ClosureExpr<'tcx>) -> Expression {
        let span = self.thir[id].span;
        let Ok((thir, root)) = self.resolver.tcx.thir_body(closure.closure_id) else {
            return self.unresolved(id, "a closure body");
        };
        let thir = thir.borrow();
        let _owner = self.resolver.enter(closure.closure_id.to_def_id());
        let mut inner = BodyResolver::new(self.resolver, &thir, closure.closure_id.to_def_id());
        let mut captures = Vec::new();
        let closure_span = self.resolver.span(span);
        for capture in self.resolver.tcx.closure_captures(closure.closure_id) {
            let variable = LocalVarId(capture.get_root_variable());
            if let Some(local) = self.local(variable) {
                // A closure that borrows a local leaves it where it is; one that takes it
                // owns it from here on.
                match capture.info.capture_kind {
                    // The whole local goes to the closure.
                    UpvarCapture::ByValue | UpvarCapture::ByUse
                        if capture.place.projections.is_empty() =>
                    {
                        self.record_capture(local, closure_span);
                        if !captures.contains(&local) {
                            captures.push(local);
                        }
                    }
                    // A part of it does. One with a destructor leaves the rest behind.
                    UpvarCapture::ByValue | UpvarCapture::ByUse => {
                        if capture
                            .place
                            .ty()
                            .needs_drop(self.resolver.tcx, self.typing_env)
                        {
                            self.resolver.error(
                                span,
                                "rydshift: a closure that takes part of a value with a destructor is not supported",
                            );
                        }
                    }
                    UpvarCapture::ByRef(_) => {}
                }
                inner.local_ids.insert(variable, local);
            }
        }
        inner.locals.clone_from(&self.locals);
        inner.temporary_scopes.clone_from(&self.temporary_scopes);
        let params = inner.params(true);
        let body = inner.expr(root);
        self.locals = inner.locals;
        self.temporary_scopes = inner.temporary_scopes;
        Expression {
            kind: ExpressionKind::Closure {
                kind: match closure.args {
                    UpvarArgs::Closure(_) => ClosureKind::Function,
                    UpvarArgs::Coroutine(_) => ClosureKind::Coroutine,
                    UpvarArgs::CoroutineClosure(_) => {
                        return self.unresolved(id, "an async closure");
                    }
                },
                params,
                body: Box::new(body),
                captures,
            },
            ty: self.ty(self.thir[id].ty, span),
            span: closure_span,
        }
    }
}
