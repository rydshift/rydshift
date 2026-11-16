//! The closures of the crate a worker's message may hold. A closure crosses as what it captured
//! and the function of its captures that makes it, which its module registers, so the closures
//! that may cross are those a message's type or a codec handed to generic code names
//! (`host/web/messages.rs`), and those an `impl Trait` the crate gives hides, which code of
//! another crate may send.

use rustc_hir::def::DefKind;
use rustc_hir::def_id::{DefId, LocalDefId};
use rustc_middle::ty::TyKind;
use rydshift_ir::symbol::SpanId;

use super::Resolver;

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
}
