//! What the parameters of a closure, or of a function of the program's made a value, that are
//! shared references refer to, as rustc lays it out or as the item is handed it: a back end that
//! holds it by value places a copy the standard library lends the callable in storage of that
//! size, as Rust's copy lies in a slot of the adapter's.

use rustc_middle::thir::ExprId;
use rustc_middle::ty::{self, Ty, TyKind};
use rustc_span::Span;
use rydshift_ir::body::{BoundWithin, HandedBorrow, ParamReferent, ValueReferent};
use rydshift_ir::expression::Expression;
use rydshift_ir::item::Param;
use rydshift_ir::pattern::Pattern;
use rydshift_ir::places::reads_place_of;
use rydshift_ir::symbol::SpanId;

use super::BodyResolver;

impl<'tcx> BodyResolver<'_, 'tcx> {
    /// Records how what each of `params`, a closure's whose body is `body`, refers to is laid out,
    /// where it is a shared reference to a sized value, in a crate that makes addresses. One of a
    /// generic type is measured by a layout the item is handed, which it is handed only where the
    /// body may read the address of the parameter's place.
    pub(in crate::resolve) fn record_param_referents(
        &mut self,
        params: &[Param],
        body: &Expression,
    ) {
        if !self.resolver.makes_addresses() {
            return;
        }
        let thir = self.thir;
        // The closure's environment is its first parameter, which `params` leaves out.
        for (param, declared) in params.iter().zip(thir.params.iter().skip(1)) {
            let Some(referent) = self.sized_referent(declared.ty) else {
                continue;
            };
            let within = if let Some(laid) = self.laid_within(referent, &[]) {
                BoundWithin::Laid(laid)
            } else {
                let read = std::iter::once(param.local)
                    .chain(
                        param
                            .pattern
                            .iter()
                            .flat_map(Pattern::bound_locals)
                            .map(|(local, _)| local),
                    )
                    .any(|local| reads_place_of(body, local));
                let span = declared
                    .pat
                    .as_deref()
                    .map_or(rustc_span::DUMMY_SP, |pattern| pattern.span);
                let Some(within) = read
                    .then(|| self.handed_steps(referent, &[], span))
                    .flatten()
                else {
                    continue;
                };
                self.handed_borrows.push(HandedBorrow {
                    span: param.span,
                    within,
                });
                BoundWithin::Handed(param.span)
            };
            self.param_referents.push(ParamReferent {
                local: param.local,
                within,
            });
        }
    }

    /// Records how what each parameter of `function`, a function of the program's made a value
    /// at `id`, refers to is laid out, where it is a shared reference to a sized value, in a crate
    /// that makes addresses. One of a generic type is measured by a layout the item is handed,
    /// which it is handed only where the value is handed to the standard library, which lends it
    /// copies: one layout for each value, so the first such type alone. `at` is the value's
    /// span as the body names it.
    pub(in crate::resolve) fn record_value_referents(
        &mut self,
        id: ExprId,
        function: Ty<'tcx>,
        (span, at): (Span, SpanId),
    ) {
        if !self.resolver.makes_addresses() || !matches!(function.kind(), TyKind::FnDef(..)) {
            return;
        }
        let tcx = self.resolver.tcx;
        let signature = tcx.instantiate_bound_regions_with_erased(function.fn_sig(tcx));
        let mut handed: Option<Ty<'tcx>> = None;
        for (position, input) in signature.inputs().iter().enumerate() {
            let Some(referent) = self.sized_referent(*input) else {
                continue;
            };
            let within = if let Some(laid) = self.laid_within(referent, &[]) {
                BoundWithin::Laid(laid)
            } else if handed == Some(referent) {
                BoundWithin::Handed(at)
            } else if handed.is_none()
                && self.std_called.contains_key(&id)
                && let Some(within) = self.handed_steps(referent, &[], span)
            {
                handed = Some(referent);
                self.handed_borrows.push(HandedBorrow { span: at, within });
                BoundWithin::Handed(at)
            } else {
                continue;
            };
            let referent = self.ty(referent, span);
            self.value_referents.push(ValueReferent {
                span: at,
                position,
                referent,
                within,
            });
        }
    }

    /// What `reference` refers to, where it is a shared reference to a sized value.
    fn sized_referent(&self, reference: Ty<'tcx>) -> Option<Ty<'tcx>> {
        let TyKind::Ref(_, referent, ty::Mutability::Not) = reference.kind() else {
            return None;
        };
        referent
            .is_sized(self.resolver.tcx, self.typing_env)
            .then_some(*referent)
    }
}
