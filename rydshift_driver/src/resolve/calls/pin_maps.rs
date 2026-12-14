//! A pin's `map_unchecked` and `map_unchecked_mut`: the pin of what the closure gives of the
//! reference the pin holds, which a pin of a reference is in every back end.

use rustc_middle::ty::{Ty, TyKind};
use rustc_span::def_id::DefId;
use rydshift_ir::call::{Call, CallItem};
use rydshift_ir::expression::{CallReceiver, Expression, ExpressionKind};
use rydshift_ir::std_item::future::FutureFunction;
use rydshift_ir::std_item::item::StdItem;
use rydshift_ir::std_sites::LibrarySite;
use rydshift_ir::symbol::{CallerLocation, SpanId, StdPanicSite};
use rydshift_ir::types::Type;

use super::super::body::{BodyResolver, FnTrait};
use super::super::paths::std_key;
use super::called::trait_site;
use super::site::{CallOperands, CallSite};

/// Which of a pin's maps a call is: the function that reaches the reference, and the line in
/// `core::pin` a tracked closure is called from.
fn pin_map(key: &str) -> Option<(FutureFunction, LibrarySite)> {
    match key {
        "core::pin::Pin::map_unchecked" => {
            Some((FutureFunction::PinAsRef, LibrarySite::PinMapUnchecked))
        }
        "core::pin::Pin::map_unchecked_mut" => {
            Some((FutureFunction::PinAsMut, LibrarySite::PinMapUncheckedMut))
        }
        _ => None,
    }
}

impl<'tcx> BodyResolver<'_, 'tcx> {
    /// The call at `site` of a pin's `map_unchecked` or `map_unchecked_mut`.
    pub(super) fn mapped_pin<'operands>(
        &mut self,
        site: &CallSite<'tcx>,
        callee: DefId,
        operands: CallOperands<'operands>,
    ) -> Result<Expression, CallOperands<'operands>> {
        let Some((reach, line)) = pin_map(&std_key(self.resolver.tcx, callee)) else {
            return Err(operands);
        };
        let (Some(pin_ty), Some(mapper_ty)) = (site.operands.first(), site.operands.get(1)) else {
            self.resolver.error(
                site.span,
                "rydshift: a pin's map without its pin and closure",
            );
            return Ok(self.unsupported_value(site));
        };
        let (Some(reference), Some(mapped)) = (pinned(*pin_ty), pinned(site.output)) else {
            self.resolver
                .error(site.span, "rydshift: a pin's map of what is no pin");
            return Ok(self.unsupported_value(site));
        };
        let mut values = self.resolved_operands(operands).into_iter();
        let (Some(pin), Some(mapper)) = (values.next(), values.next()) else {
            self.resolver.error(
                site.span,
                "rydshift: a pin's map without its pin and closure",
            );
            return Ok(self.unsupported_value(site));
        };
        let span = self.resolver.span(site.span);
        let reached = pin_call(reach, pin, self.ty(reference, site.span), span);
        // `map_unchecked` calls the closure by `FnOnce`: a tracked closure reports the line it is
        // called on in `core::pin`, and a tracked function the line of `call_once`'s shim.
        let shim = trait_site(FnTrait::FnOnce);
        // A function made where its use says what it reports is handed no location.
        let made = matches!(mapper_ty.kind(), TyKind::FnDef(..))
            && !matches!(&mapper.ty, Type::Function { caller, .. } if caller.tracks());
        let caller = match mapper_ty.kind() {
            TyKind::Closure(definition, _) | TyKind::CoroutineClosure(definition, _)
                if self.resolver.tracks(*definition) =>
            {
                Some(CallerLocation::Std(StdPanicSite::Library(line)))
            }
            TyKind::FnDef(definition, arguments)
                if !made
                    && self.resolver.requires_caller(
                        *definition,
                        arguments.skip_binder(),
                        self.typing_env,
                    ) =>
            {
                Some(shim)
            }
            TyKind::Param(_) | TyKind::Alias(..) => {
                Some(CallerLocation::Std(StdPanicSite::Library(line)))
            }
            TyKind::Dynamic(..) => Some(shim),
            _ => None,
        };
        let given = Expression {
            kind: ExpressionKind::CallValue {
                callee: Box::new(mapper),
                arguments: vec![reached],
                receiver: CallReceiver::Consumed,
                caller,
                trait_caller: (!made).then_some(shim),
            },
            ty: self.ty(mapped, site.span),
            span,
        };
        Ok(pin_call(
            FutureFunction::PinNewUnchecked,
            given,
            self.ty(site.output, site.span),
            span,
        ))
    }
}

/// The call of `item`, a function of `core::pin`, of `argument`, which gives a value of `ty`.
pub(super) fn pin_call(
    item: FutureFunction,
    argument: Expression,
    ty: Type,
    span: SpanId,
) -> Expression {
    Expression {
        kind: ExpressionKind::Call {
            call: Call {
                item: CallItem::Std(StdItem::Future(item)),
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
    }
}

/// The pointer a `Pin` of `ty` holds.
fn pinned(ty: Ty<'_>) -> Option<Ty<'_>> {
    match ty.kind() {
        TyKind::Adt(_, arguments) => arguments.types().next(),
        _ => None,
    }
}
