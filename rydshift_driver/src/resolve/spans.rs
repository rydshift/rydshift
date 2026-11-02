//! The source positions a crate's IR refers to.

use rustc_middle::ty::TyCtxt;
use rustc_span::{RemapPathScopeComponents, Span};
use rydshift_ir::symbol::{CrateKey, Location, PanicLocation, SourceFileId, SpanId};

/// The source positions of the crate's IR that it refers to by `SpanId`.
pub struct SpanTable {
    krate: CrateKey,
    spans: Vec<Span>,
    source_files: Vec<String>,
}

impl SpanTable {
    pub(super) fn new(krate: CrateKey) -> Self {
        SpanTable {
            krate,
            spans: Vec::new(),
            source_files: Vec::new(),
        }
    }

    /// The location rustc hands a `#[track_caller]` callee for `span`.
    pub(super) fn caller_location(&mut self, tcx: TyCtxt<'_>, span: Span) -> PanicLocation {
        let topmost = span.ctxt().outer_expn().expansion_cause().unwrap_or(span);
        let caller = tcx.sess.source_map().lookup_char_pos(topmost.lo());
        let file = caller
            .file
            .name
            .display(RemapPathScopeComponents::MACRO)
            .to_string_lossy()
            .into_owned();
        PanicLocation {
            file: intern_source_file(&mut self.source_files, file),
            line: rustc_u32(caller.line),
            column: rustc_u32(caller.col_display).wrapping_add(1),
        }
    }

    /// The location at `line` and `column` of the file rustc names `file`.
    pub(super) fn file_location(&mut self, file: String, line: u32, column: u32) -> PanicLocation {
        PanicLocation {
            file: intern_source_file(&mut self.source_files, file),
            line,
            column,
        }
    }

    pub(super) fn source_files(&self) -> &[String] {
        &self.source_files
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

fn intern_source_file(source_files: &mut Vec<String>, file: String) -> SourceFileId {
    let index = match source_files.iter().position(|source| source == &file) {
        Some(index) => index,
        None => {
            let index = source_files.len();
            source_files.push(file);
            index
        }
    };
    SourceFileId(rustc_u32(index))
}

/// rustc's `as u32` of a line, a column or an index: its low 32 bits.
fn rustc_u32(value: usize) -> u32 {
    let [first, second, third, fourth, ..] = value.to_le_bytes();
    u32::from_le_bytes([first, second, third, fourth])
}

#[cfg(test)]
mod tests {
    use super::{SourceFileId, intern_source_file};

    #[test]
    fn source_files_are_interned_in_first_seen_order() {
        let mut files = Vec::new();
        assert_eq!(
            intern_source_file(&mut files, "src/first.rs".to_owned()),
            SourceFileId(0)
        );
        assert_eq!(
            intern_source_file(&mut files, "src/second.rs".to_owned()),
            SourceFileId(1)
        );
        assert_eq!(
            intern_source_file(&mut files, "src/first.rs".to_owned()),
            SourceFileId(0)
        );
        assert_eq!(files, ["src/first.rs", "src/second.rs"]);
    }
}
