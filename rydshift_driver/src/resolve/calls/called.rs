//! A call of a value: a closure, a function pointer, a box of a function or a parameter taken
//! as one, and the locations it hands what it calls.

use rustc_middle::thir::{ExprId, ExprKind};
use rustc_middle::ty::TyKind;
use rydshift_ir::expression::{CallReceiver, Expression, ExpressionKind};
use rydshift_ir::std_sites::LibrarySite;
use rydshift_ir::symbol::{CallerLocation, StdPanicSite};

use super::super::body::{BodyResolver, FnTrait};

/// The line of the function trait's method `through` names, which Rust's shims report.
pub(super) fn trait_site(through: FnTrait) -> CallerLocation {
    CallerLocation::Std(StdPanicSite::Library(match through {
        FnTrait::Fn => LibrarySite::FnCall,
        FnTrait::FnMut => LibrarySite::FnMutCallMut,
        FnTrait::FnOnce => LibrarySite::FnOnceCallOnce,
    }))
}

impl BodyResolver<'_, '_> {
    pub(super) fn call_function_value(
        &mut self,
        id: ExprId,
        args: &[ExprId],
        receiver: CallReceiver,
        through: Option<FnTrait>,
    ) -> Expression {
        let span = self.thir[id].span;
        let (Some(callee), Some(tuple)) = (args.first(), args.get(1)) else {
            return self.unresolved(id, "a malformed closure call");
        };
        let tuple = self.strip_scopes(*tuple);
        let ExprKind::Tuple { fields } = &self.thir[tuple].kind else {
            return self.unresolved(id, "a closure call with a dynamic argument tuple");
        };
        // A `#[track_caller]` closure is handed where it is called: as itself, through generic
        // code or an opaque type; through a `dyn`, by its vtable's shim, which hands the line of
        // the trait's method. Any other callable takes no location and ignores it.
        let callee_ty = self.thir[*callee].ty.peel_refs();
        let held = callee_ty.boxed_ty().unwrap_or(callee_ty);
        let caller = match held.kind() {
            TyKind::Closure(definition, _) | TyKind::CoroutineClosure(definition, _)
                if self.resolver.tracks(*definition) =>
            {
                Some(self.caller(span))
            }
            TyKind::FnDef(definition, arguments)
                if self.resolver.requires_caller(
                    *definition,
                    arguments.skip_binder(),
                    self.typing_env,
                ) =>
            {
                through.map(trait_site)
            }
            TyKind::Param(_) | TyKind::Alias(..) => Some(self.caller(span)),
            TyKind::Dynamic(..) => through.map(trait_site),
            _ => None,
        };
        Expression {
            kind: ExpressionKind::CallValue {
                callee: Box::new(self.expr(*callee)),
                arguments: fields.iter().map(|field| self.expr(*field)).collect(),
                receiver,
                caller,
                trait_caller: through.map(trait_site),
            },
            ty: self.ty(self.thir[id].ty, span),
            span: self.resolver.span(span),
        }
    }
}
