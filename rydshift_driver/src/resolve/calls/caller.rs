//! Which calls hand their callee the caller's location, as a `#[track_caller]` callee takes it.

use rustc_attr_ir::LangItem;
use rustc_hir::def_id::DefId;
use rustc_middle::thir::ExprId;
use rustc_middle::ty::{GenericArgsRef, Instance};
use rustc_span::Span;
use rydshift_ir::std_sites::LibrarySite;
use rydshift_ir::symbol::{CallerLocation, StdPanicSite};

use super::super::body::BodyResolver;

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
        self.requires_caller(def_id, generic_args)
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
    /// the `Fn` trait a bound calls it through, and its definition through a reification shim.
    pub(in crate::resolve) fn value_caller(
        &self,
        id: ExprId,
        def_id: DefId,
        generic_args: GenericArgsRef<'tcx>,
    ) -> Option<CallerLocation> {
        if !self.requires_caller(def_id, generic_args) {
            return None;
        }
        let id = self.strip_scopes(id);
        Some(if self.reified.contains(&id) {
            CallerLocation::Unlocated {
                definition: self
                    .resolver
                    .caller_location(self.resolver.tcx.def_span(def_id)),
            }
        } else {
            CallerLocation::Handed
        })
    }

    pub(in crate::resolve) fn requires_caller(
        &self,
        def_id: DefId,
        generic_args: GenericArgsRef<'tcx>,
    ) -> bool {
        let tcx = self.resolver.tcx;
        let instance = Instance::try_resolve(tcx, self.typing_env, def_id, generic_args)
            .ok()
            .flatten();
        match instance {
            // A call Rust resolves hands what the function it reaches takes.
            Some(instance) => instance.def.requires_caller_location(tcx),
            // A call through a bound hands its location where the impl it reaches tracks, which
            // any impl in the trait's crate may.
            None if tcx.trait_of_assoc(def_id).is_some() => {
                self.resolver.requirement_caller(def_id).handed()
            }
            None => self.resolver.tracks(def_id),
        }
    }
}
