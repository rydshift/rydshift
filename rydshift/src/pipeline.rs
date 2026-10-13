//! The stages of a compilation, as types. Each stage is consumed to produce the next, so a
//! back end can only ever be handed modules that resolved completely.
//!
//! ```text
//! Analyzed (rustc's analysis) -> Resolved (the Rydshift IR) -> Generated (output files)
//! ```
//!
//! A module with something untranslatable is reported and left out; the other modules go on,
//! and the failure travels with the stages so the build still fails at the end.

use std::cell::Cell;

use rustc_middle::ty::TyCtxt;
use rustc_span::ErrorGuaranteed;

use crate::codegen::traits::{Backend, Diagnostics, OutputFile};
use crate::ir::Crate;
use crate::ir::symbol::SpanId;
use crate::resolve::{SpanTable, resolve_crate};

/// Whether the build may compile what TypeScript cannot express to WebAssembly.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Wasm {
    Disabled,
    Enabled,
}

/// A crate rustc has parsed, expanded and type-checked.
pub struct Analyzed<'tcx> {
    tcx: TyCtxt<'tcx>,
    wasm: Wasm,
}

impl<'tcx> Analyzed<'tcx> {
    pub fn new(tcx: TyCtxt<'tcx>, wasm: Wasm) -> Self {
        Analyzed { tcx, wasm }
    }

    /// Builds the IR. What has no IR form is reported at its span.
    pub fn resolve(self) -> Resolved<'tcx> {
        let resolution = resolve_crate(self.tcx, self.wasm);
        Resolved {
            tcx: self.tcx,
            krate: resolution.krate,
            spans: resolution.spans,
            failure: resolution.failure,
        }
    }
}

/// A crate in the Rydshift IR: every module in it resolved completely. Only
/// `Analyzed::resolve` makes one.
pub struct Resolved<'tcx> {
    tcx: TyCtxt<'tcx>,
    krate: Crate,
    spans: SpanTable,
    failure: Option<ErrorGuaranteed>,
}

impl Resolved<'_> {
    /// Runs a back end over the crate.
    pub fn generate(self, backend: &impl Backend) -> Generated {
        let reporter = Reporter {
            resolved: &self,
            failure: Cell::new(None),
        };
        let files = backend.generate_crate(&self.krate, &reporter);
        Generated {
            files,
            failure: self.failure.or(reporter.failure.get()),
        }
    }
}

/// Reports a back end's errors at the source positions the IR carries.
struct Reporter<'r, 'tcx> {
    resolved: &'r Resolved<'tcx>,
    failure: Cell<Option<ErrorGuaranteed>>,
}

impl Diagnostics for Reporter<'_, '_> {
    fn error(&self, span: SpanId, message: String) {
        let dcx = self.resolved.tcx.dcx();
        let guarantee = match self.resolved.spans.get(span) {
            Some(span) => dcx.span_err(span, message),
            None => dcx.err(message),
        };
        self.failure.set(Some(guarantee));
    }
}

/// The files a back end produced, and whether any stage reported an error. Only
/// `Resolved::generate` makes one.
pub struct Generated {
    files: Vec<OutputFile>,
    failure: Option<ErrorGuaranteed>,
}

impl Generated {
    pub fn into_parts(self) -> (Vec<OutputFile>, Option<ErrorGuaranteed>) {
        (self.files, self.failure)
    }
}
