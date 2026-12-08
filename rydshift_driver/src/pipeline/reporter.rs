//! How the errors a back end reports of a crate reach rustc.

use std::cell::Cell;

use rustc_middle::ty::TyCtxt;
use rustc_span::ErrorGuaranteed;
use rydshift_ir::LinkedLocations;
use rydshift_ir::backend::Diagnostics;
use rydshift_ir::symbol::SpanId;

use crate::resolve::spans::SpanTable;

/// Reports a back end's errors at the source positions the IR carries.
pub(super) struct Reporter<'r, 'tcx> {
    pub(super) tcx: TyCtxt<'tcx>,
    /// The crate's own spans.
    pub(super) spans: &'r SpanTable,
    /// Where the spans of the crates it links are.
    pub(super) linked: &'r LinkedLocations,
    pub(super) failure: Cell<Option<ErrorGuaranteed>>,
}

impl Diagnostics for Reporter<'_, '_> {
    fn error(&self, span: SpanId, message: String) {
        let dcx = self.tcx.dcx();
        let guarantee = match (self.spans.get(span), self.linked.get(span)) {
            (Some(span), _) => dcx.span_err(span, message),
            (None, Some(location)) => dcx.err(format!("{message}\n  --> {location}")),
            (None, None) => dcx.err(message),
        };
        self.failure.set(Some(guarantee));
    }

    fn error_unplaced(&self, message: String) {
        self.failure.set(Some(self.tcx.dcx().err(message)));
    }

    fn note(&self, span: SpanId, message: String) {
        let dcx = self.tcx.dcx();
        match (self.spans.get(span), self.linked.get(span)) {
            (Some(span), _) => dcx.span_note(span, message),
            (None, Some(location)) => dcx.note(format!("{message}\n  --> {location}")),
            (None, None) => dcx.note(message),
        }
    }
}
