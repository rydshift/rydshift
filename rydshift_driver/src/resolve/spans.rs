//! The source positions a crate's IR refers to.

use rustc_data_structures::fx::FxHashMap;
use rustc_middle::ty::TyCtxt;
use rustc_span::{BytePos, RemapPathScopeComponents, Span};
use rydshift_ir::symbol::{
    CrateKey, FileOfSpans, PanicLocation, SourceFileId, SpanId, SpanLocations,
};

/// The source positions of the crate's IR that it refers to by `SpanId`.
pub struct SpanTable {
    krate: CrateKey,
    spans: Vec<Span>,
    source_files: Vec<String>,
    source_file_index: FxHashMap<String, SourceFileId>,
}

impl SpanTable {
    pub(super) fn new(krate: CrateKey) -> Self {
        SpanTable {
            krate,
            spans: Vec::new(),
            source_files: Vec::new(),
            source_file_index: FxHashMap::default(),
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
            file: intern_source_file(&mut self.source_files, &mut self.source_file_index, file),
            line: rustc_u32(caller.line),
            column: rustc_u32(caller.col_display).wrapping_add(1),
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

    pub(super) fn len(&self) -> usize {
        self.spans.len()
    }

    pub(super) fn truncate(&mut self, len: usize) {
        self.spans.truncate(len);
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
    pub fn locations(&self, tcx: TyCtxt<'_>) -> SpanLocations {
        let source_map = tcx.sess.source_map();
        let mut locations = SpanLocations::default();
        // Each file by where it begins, which no other file shares.
        let mut files: FxHashMap<BytePos, FileOfSpans> = FxHashMap::default();
        for span in &self.spans {
            let start = source_map.lookup_char_pos(span.lo());
            let file = *files.entry(start.file.start_pos).or_insert_with(|| {
                locations.file(
                    source_map
                        .filename_for_diagnostics(&start.file.name)
                        .to_string(),
                )
            });
            locations.push(file, start.line, start.col.0.saturating_add(1));
        }
        locations
    }
}

fn intern_source_file(
    source_files: &mut Vec<String>,
    source_file_index: &mut FxHashMap<String, SourceFileId>,
    file: String,
) -> SourceFileId {
    if let Some(id) = source_file_index.get(&file).copied() {
        return id;
    }
    let id = SourceFileId(rustc_u32(source_files.len()));
    source_file_index.insert(file.clone(), id);
    source_files.push(file);
    id
}

/// rustc's `as u32` of a line, a column or an index: its low 32 bits.
fn rustc_u32(value: usize) -> u32 {
    let [first, second, third, fourth, ..] = value.to_le_bytes();
    u32::from_le_bytes([first, second, third, fourth])
}

#[cfg(test)]
mod tests {
    use rustc_data_structures::fx::FxHashMap;

    use super::{SourceFileId, intern_source_file};

    #[test]
    fn source_files_are_interned_in_first_seen_order() {
        let mut files = Vec::new();
        let mut index = FxHashMap::default();
        assert_eq!(
            intern_source_file(&mut files, &mut index, "src/first.rs".to_owned()),
            SourceFileId(0)
        );
        assert_eq!(
            intern_source_file(&mut files, &mut index, "src/second.rs".to_owned()),
            SourceFileId(1)
        );
        assert_eq!(
            intern_source_file(&mut files, &mut index, "src/first.rs".to_owned()),
            SourceFileId(0)
        );
        assert_eq!(files, ["src/first.rs", "src/second.rs"]);
    }
}
