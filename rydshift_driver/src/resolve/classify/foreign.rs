//! What the crate declares in `extern` blocks, as an island asks its host for it.

use rustc_hir::def_id::LOCAL_CRATE;
use rydshift_ir::island::manifest::ForeignImport;

use super::home::file_of;
use crate::resolve::Resolver;

/// The module a WebAssembly import comes from when its declaration names none.
const DEFAULT_IMPORT_MODULE: &str = "env";

/// Every function and static the crate declares in an `extern` block that has a place in a
/// source file: the module and name an island imports it by.
pub(super) fn foreign_imports(resolver: &Resolver<'_>) -> Vec<ForeignImport> {
    let tcx = resolver.tcx;
    let modules = tcx.wasm_import_module_map(LOCAL_CRATE);
    tcx.hir_crate_items(())
        .foreign_items()
        .filter_map(|item| {
            let def = item.owner_id.def_id;
            let span = tcx.def_span(def);
            let place = tcx.sess.source_map().lookup_char_pos(span.lo());
            Some(ForeignImport {
                module: modules
                    .get(&def.to_def_id())
                    .map_or_else(|| DEFAULT_IMPORT_MODULE.to_owned(), String::clone),
                name: tcx
                    .codegen_fn_attrs(def)
                    .symbol_name
                    .unwrap_or_else(|| tcx.item_name(def.to_def_id()))
                    .to_string(),
                file: file_of(tcx, span)?,
                line: place.line,
                // Counted from one, as a column of text is.
                column: resolver.column_on_disk(span.lo()).saturating_add(1),
            })
        })
        .collect()
}
