//! Where the export of an island function can be written: the end of the module the function
//! is declared in, as a place in a source file.

use std::collections::BTreeSet;
use std::path::PathBuf;

use rustc_hir::def::DefKind;
use rustc_hir::def_id::{CRATE_DEF_ID, LocalDefId};
use rustc_middle::middle::codegen_fn_attrs::CodegenFnAttrFlags;
use rustc_middle::ty::TyCtxt;
use rustc_span::def_id::LocalModId;
use rustc_span::{BytePos, FileName, Span};

use crate::island::classification::{CannotCross, Home, Safety};
use crate::island::manifest::Position;

/// The file `span` is written in, as it is found on disk.
pub(super) fn file_of(tcx: TyCtxt<'_>, span: Span) -> Option<PathBuf> {
    let file = tcx.sess.source_map().lookup_source_file(span.lo());
    let FileName::Real(name) = &file.name else {
        return None;
    };
    // A file that cannot be found again is no place to write an export.
    std::fs::canonicalize(name.local_path()?).ok()
}

/// The source of the module `module`: its file, and where in it the module ends.
struct ModuleSource {
    file: PathBuf,
    position: Position,
}

fn module_source(tcx: TyCtxt<'_>, module: LocalDefId) -> Result<ModuleSource, CannotCross> {
    let (contents, declaration) = tcx.hir_get_module(LocalModId::new_unchecked(module));
    let inner = contents.spans.inner_span;
    if inner.from_expansion() || declaration.from_expansion() {
        return Err(CannotCross::ModuleFromMacro);
    }
    let file = file_of(tcx, inner).ok_or(CannotCross::ModuleWithoutFile)?;
    // A module written between braces is inside its own declaration; one with a file of its
    // own, as the crate's root is, ends where the file does.
    if module == CRATE_DEF_ID || !declaration.contains(inner) {
        return Ok(ModuleSource {
            file,
            position: Position::End,
        });
    }
    // The contents of a module between braces end with the brace that closes it.
    let brace = inner.hi() - BytePos(1);
    let source = tcx.sess.source_map().lookup_source_file(brace);
    let text = source.src.as_ref().ok_or(CannotCross::ModuleWithoutFile)?;
    let start = usize::try_from(source.relative_position(brace).0)
        .map_err(|_| CannotCross::ModuleWithoutFile)?;
    let closing = text.get(start..).ok_or(CannotCross::ModuleFromMacro)?;
    let after = closing
        .strip_prefix('}')
        .ok_or(CannotCross::ModuleFromMacro)?;
    let rest_of_line = after.lines().next().unwrap_or_default().trim_start();
    if !rest_of_line.is_empty() && !rest_of_line.starts_with("//") {
        return Err(CannotCross::CodeAfterModule);
    }
    Ok(ModuleSource {
        file,
        position: Position::Brace(u64::from(source.original_relative_byte_pos(brace).0)),
    })
}

/// The source file of the crate's root module.
pub(super) fn root_file(tcx: TyCtxt<'_>) -> Option<PathBuf> {
    module_source(tcx, CRATE_DEF_ID)
        .ok()
        .map(|source| source.file)
}

/// The files that are the source of more than one module. What is written at the end of
/// such a file is written into each of those modules.
pub(super) fn shared_files(tcx: TyCtxt<'_>, modules: &[LocalDefId]) -> BTreeSet<PathBuf> {
    let mut seen = BTreeSet::new();
    let mut shared = BTreeSet::new();
    for module in modules {
        if let Ok(ModuleSource {
            file,
            position: Position::End,
        }) = module_source(tcx, *module)
            && !seen.insert(file.clone())
        {
            shared.insert(file);
        }
    }
    shared
}

/// Where the export of the function `def` is written, or why it cannot be written anywhere.
pub(super) fn home(
    tcx: TyCtxt<'_>,
    def: LocalDefId,
    shared: &BTreeSet<PathBuf>,
) -> Result<Home, CannotCross> {
    let module = tcx.local_parent(def);
    if tcx.def_kind(module) != DefKind::Mod {
        return Err(CannotCross::OutsideModule);
    }
    if tcx
        .codegen_fn_attrs(def)
        .flags
        .contains(CodegenFnAttrFlags::TRACK_CALLER)
    {
        return Err(CannotCross::TrackCaller);
    }
    let source = module_source(tcx, module)?;
    if source.position == Position::End && shared.contains(&source.file) {
        return Err(CannotCross::ModuleFileShared);
    }
    Ok(Home {
        file: source.file,
        position: source.position,
        function: tcx.item_ident(def).to_string(),
        safety: if tcx.fn_sig(def).skip_binder().safety().is_unsafe() {
            Safety::Unsafe
        } else {
            Safety::Safe
        },
    })
}
