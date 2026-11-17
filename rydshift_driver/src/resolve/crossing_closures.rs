//! The closures of the crate a worker's message may hold. A closure crosses as what it captured
//! and the function of its captures that makes it, which its module registers, so the closures
//! that may cross are those a message's type or a codec handed to generic code names
//! (`host/web/messages.rs`), and those an `impl Trait` the crate gives hides, which code of
//! another crate may send.

use rustc_hir::def::DefKind;
use rustc_hir::def_id::{DefId, LocalDefId};
use rustc_middle::ty::TyKind;
use rydshift_ir::host::web::workers::{ClosureInstance, ClosureInstances};
use rydshift_ir::symbol::SpanId;

use super::Resolver;
use super::body::BodyResolver;

impl Resolver<'_> {
    /// Records that a worker's message may hold a value of the closure `closure`.
    pub(in crate::resolve) fn record_crossing_closure(&self, closure: DefId) {
        if let Some(local) = closure.as_local() {
            self.crossing_closures.borrow_mut().insert(local);
        }
    }

    /// Records where the closure `closure` is written, as its expression's span.
    pub(in crate::resolve) fn record_closure_span(&self, closure: LocalDefId, span: SpanId) {
        self.closure_spans.borrow_mut().insert(closure, span);
    }

    /// Where each closure a worker's message may hold is written, in order.
    pub(in crate::resolve) fn crossing_closure_spans(&self) -> Vec<SpanId> {
        let tcx = self.tcx;
        // What an `impl Trait` of the crate hides may be sent by code of another crate.
        for opaque in tcx
            .hir_crate_items(())
            .definitions()
            .filter(|def_id| tcx.def_kind(*def_id) == DefKind::OpaqueTy)
        {
            let hidden = tcx
                .type_of(opaque)
                .instantiate_identity()
                .skip_normalization();
            for part in hidden.walk().filter_map(|part| part.as_type()) {
                if let TyKind::Closure(closure, _) = part.kind() {
                    self.record_crossing_closure(*closure);
                }
            }
        }
        let spans = self.closure_spans.borrow();
        let mut crossing: Vec<SpanId> = self
            .crossing_closures
            .borrow()
            .iter()
            .filter_map(|closure| spans.get(closure).copied())
            .collect();
        crossing.sort_by_key(|span| span.index);
        crossing.dedup();
        crossing
    }

    /// Each closure written in a generic function that a worker's message may hold, with the
    /// instances rustc makes of the function, which its module registers it for.
    pub(in crate::resolve) fn closure_instances(&self) -> Vec<ClosureInstances> {
        let tcx = self.tcx;
        let closures: Vec<LocalDefId> = self.crossing_closures.borrow().iter().copied().collect();
        let mut found = Vec::new();
        for closure in closures {
            let owner = tcx.typeck_root_def_id(closure.to_def_id());
            if !tcx.generics_of(owner).requires_monomorphization(tcx) {
                continue;
            }
            let span_id = self.closure_spans.borrow().get(&closure).copied();
            let (Some(span_id), Some(local), Some(symbol)) =
                (span_id, owner.as_local(), self.symbol_of(owner))
            else {
                continue;
            };
            // A body rustc cannot build is reported where it is resolved.
            let Ok((thir, _)) = tcx.thir_body(local) else {
                continue;
            };
            let thir = thir.borrow();
            let _owner = self.enter(owner);
            let body = BodyResolver::new(self, &thir, owner);
            let span = tcx.def_span(closure);
            let instances = body
                .owner_instances(owner)
                .into_iter()
                .map(|arguments| ClosureInstance {
                    key: body.instance_key(arguments, span),
                    enclosing: body.function_call(symbol, owner, arguments, span),
                })
                .collect();
            let (keyed_by, consts) = body.instance_keyed_by(owner, span);
            found.push(ClosureInstances {
                span: span_id,
                keyed_by,
                consts,
                instances,
            });
        }
        found.sort_by_key(|closure| closure.span.index);
        found
    }

    /// Reports each closure written in a generic function that only settling the codecs found a
    /// worker's message may hold, after the instances it would be registered for were taken.
    pub(in crate::resolve) fn refuse_late_closures(&self, registered: &[ClosureInstances]) {
        let tcx = self.tcx;
        let spans = self.closure_spans.borrow();
        for closure in self.crossing_closures.borrow().iter() {
            let owner = tcx.typeck_root_def_id(closure.to_def_id());
            let Some(span) = spans.get(closure) else {
                continue;
            };
            if tcx.generics_of(owner).requires_monomorphization(tcx)
                && !registered.iter().any(|known| known.span == *span)
            {
                self.error(
                    tcx.def_span(*closure),
                    "rydshift: a closure written in generic code reaches a worker's message only through a type another generic function chooses, which is known too late to register it",
                );
            }
        }
    }
}
