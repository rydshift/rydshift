//! A call of a closure or a function value, through the trait of the `Fn` family that calls it.

use rustc_middle::thir::{ExprId, ExprKind};
use rustc_middle::ty::TyKind;
use rydshift_ir::expression::{CallReceiver, Expression, ExpressionKind};
use rydshift_ir::std_sites::LibrarySite;
use rydshift_ir::symbol::{CallerLocation, StdPanicSite};

use super::super::body::{BodyResolver, FnTrait};

impl<'tcx> BodyResolver<'_, 'tcx> {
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
            TyKind::Closure(definition, _) if self.resolver.tracks(*definition) => {
                Some(self.caller(span))
            }
            TyKind::FnDef(definition, arguments)
                if self.requires_caller(*definition, arguments.skip_binder()) =>
            {
                through.map(trait_method_line)
            }
            TyKind::Param(_) | TyKind::Alias(..) => Some(self.caller(span)),
            TyKind::Dynamic(..) => through.map(trait_method_line),
            _ => None,
        };
        let trait_caller = through.map(trait_method_line);
        Expression {
            kind: ExpressionKind::CallValue {
                callee: Box::new(self.expr(*callee)),
                arguments: fields.iter().map(|field| self.expr(*field)).collect(),
                receiver,
                caller,
                trait_caller,
            },
            ty: self.ty(self.thir[id].ty, span),
            span: self.resolver.span(span),
        }
    }
}

/// The line of the method of `through` a call through that trait reports.
fn trait_method_line(through: FnTrait) -> CallerLocation {
    CallerLocation::Std(StdPanicSite::Library(match through {
        FnTrait::Fn => LibrarySite::FnCall,
        FnTrait::FnMut => LibrarySite::FnMutCallMut,
        FnTrait::FnOnce => LibrarySite::FnOnceCallOnce,
    }))
}
