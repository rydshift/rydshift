//! Which calls hand their callee the caller's location, as a `#[track_caller]` callee takes it.

use rustc_attr_ir::LangItem;
use rustc_hir::def_id::DefId;
use rustc_middle::thir::ExprId;
use rustc_middle::ty::GenericArgsRef;
use rustc_span::Span;
use rydshift_ir::std_sites::LibrarySite;
use rydshift_ir::symbol::{CallerLocation, StdPanicSite};

use super::super::body::BodyResolver;
use super::called::trait_site;

impl<'tcx> BodyResolver<'_, 'tcx> {
    pub(in crate::resolve) fn call_caller(
        &self,
        def_id: DefId,
        generic_args: GenericArgsRef<'tcx>,
        span: Span,
    ) -> Option<rydshift_ir::symbol::CallerLocation> {
        if self.resolver.tcx.is_lang_item(def_id, LangItem::FuturePoll) {
            return Some(self.poll_caller(generic_args, span));
        }
        self.resolver
            .requires_caller(def_id, generic_args, self.typing_env)
            .then(|| self.caller(span))
    }

    /// What a poll hands the future it reaches, which an async body that tracks its caller
    /// reports: the line of `Pin<P>`'s `poll` where it goes through a pin, and its own location
    /// where it polls the future itself.
    fn poll_caller(&self, generic_args: GenericArgsRef<'tcx>, span: Span) -> CallerLocation {
        let polled = generic_args
            .types()
            .next()
            .map(|polled| self.ty(polled, span));
        if polled.is_some_and(|polled| polled.polled_through_pin()) {
            CallerLocation::Std(StdPanicSite::Library(LibrarySite::FuturePinPoll))
        } else {
            self.caller(span)
        }
    }

    /// Where `def_id` as the value `id` reports a panic, where it tracks its caller: the method of
    /// the `Fn` trait a bound calls it through, fixed where the standard library's function is
    /// handed it, and its definition through a reification shim.
    pub(in crate::resolve) fn value_caller(
        &self,
        id: ExprId,
        def_id: DefId,
        generic_args: GenericArgsRef<'tcx>,
    ) -> Option<CallerLocation> {
        if !self
            .resolver
            .requires_caller(def_id, generic_args, self.typing_env)
        {
            return None;
        }
        let id = self.strip_scopes(id);
        Some(if self.reified.contains(&id) {
            CallerLocation::Unlocated {
                definition: self
                    .resolver
                    .caller_location(self.resolver.tcx.def_span(def_id)),
            }
        } else if let Some(through) = self.std_called.get(&id) {
            trait_site(*through)
        } else {
            CallerLocation::Handed
        })
    }
}
