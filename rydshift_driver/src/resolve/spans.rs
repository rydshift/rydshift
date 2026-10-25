//! The source positions a crate's IR refers to.

use rustc_middle::ty::TyCtxt;
use rustc_span::Span;
use rydshift_ir::symbol::{CrateKey, Location, SpanId};

/// The source positions of the crate's IR that it refers to by `SpanId`.
pub struct SpanTable {
    krate: CrateKey,
    spans: Vec<Span>,
}

impl SpanTable {
    pub(super) fn new(krate: CrateKey) -> Self {
        SpanTable {
            krate,
            spans: Vec::new(),
        }
    }

    pub(super) fn add(&mut self, span: Span) -> SpanId {
        self.spans.push(span);
        SpanId {
            krate: self.krate,
            index: self.spans.len().saturating_sub(1),
        }
    }

    /// The position of `id`, when it is one of this crate's.
    pub fn get(&self, id: SpanId) -> Option<Span> {
        if id.krate != self.krate {
            return None;
        }
        self.spans.get(id.index).copied()
    }

    /// Where each span is in its file, for the sessions of the crates that link this one, which
    /// do not have its source.
    pub fn locations(&self, tcx: TyCtxt<'_>) -> Vec<Location> {
        let source_map = tcx.sess.source_map();
        self.spans
            .iter()
            .map(|span| {
                let start = source_map.lookup_char_pos(span.lo());
                Location {
                    file: source_map
                        .filename_for_diagnostics(&start.file.name)
                        .to_string(),
                    line: start.line,
                    column: start.col.0.saturating_add(1),
                }
            })
            .collect()
    }
}
