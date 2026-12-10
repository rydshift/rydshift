//! Where a codec is written into a linked crate: the end of the module that declares a type of
//! it, as a place in that crate's source, and the source file of its root.

use std::path::PathBuf;

use rustc_hir::def::DefKind;
use rustc_hir::def_id::{CrateNum, DefId};
use rustc_lexer::{FrontmatterAllowed, TokenKind, tokenize};
use rustc_middle::ty::TyCtxt;
use rydshift_ir::island::classification::homes::Place;
use rydshift_ir::island::classification::refusals::CannotCross;
use rydshift_ir::island::manifest::Position;

use super::home::file_of;

/// The source file of the root module of the linked crate `krate`.
pub(super) fn linked_root(tcx: TyCtxt<'_>, krate: CrateNum) -> Result<PathBuf, CannotCross> {
    let span = tcx.def_span(krate.as_def_id());
    file_of(tcx, span).ok_or(CannotCross::ModuleWithoutFile)
}

/// The end of the module of a linked crate that declares `item`, as a place in that crate's
/// source: the end of the module's own file, or the brace that closes a module written between
/// braces.
pub(super) fn linked_place(tcx: TyCtxt<'_>, item: DefId) -> Result<Place, CannotCross> {
    let module = tcx.parent(item);
    if tcx.def_kind(module) != DefKind::Mod {
        return Err(CannotCross::ModuleWithoutFile);
    }
    let item_span = tcx.def_span(item).source_callsite();
    let file = file_of(tcx, item_span).ok_or(CannotCross::ModuleWithoutFile)?;
    let at_end = Place {
        file: file.clone(),
        position: Position::End,
    };
    if module.is_crate_root() {
        return Ok(at_end);
    }
    let declaration = tcx.def_span(module);
    if declaration.from_expansion() || item_span.from_expansion() {
        return Err(CannotCross::ModuleFromMacro);
    }
    // A module with a file of its own is declared in its parent's file.
    if file_of(tcx, declaration).as_ref() != Some(&file) {
        return Ok(at_end);
    }
    let source = tcx.sess.source_map().lookup_source_file(declaration.lo());
    let start = usize::try_from(source.original_relative_byte_pos(declaration.lo()).0)
        .ok()
        .ok_or(CannotCross::ModuleWithoutFile)?;
    let text = std::fs::read_to_string(&file)
        .ok()
        .ok_or(CannotCross::ModuleWithoutFile)?;
    let brace = closing_brace(&text, start).ok_or(CannotCross::ModuleFromMacro)?;
    let after = text
        .get(brace.saturating_add(1)..)
        .ok_or(CannotCross::ModuleFromMacro)?;
    let rest_of_line = after.lines().next().unwrap_or_default().trim_start();
    if !rest_of_line.is_empty() && !rest_of_line.starts_with("//") {
        return Err(CannotCross::CodeAfterModule);
    }
    Ok(Place {
        file,
        position: Position::Brace(
            u64::try_from(brace)
                .ok()
                .ok_or(CannotCross::ModuleWithoutFile)?,
        ),
    })
}

/// The byte of `text` that closes the first block opened at or after `start`, read as Rust's
/// tokens are, so that a brace in a string, a character or a comment is none.
fn closing_brace(text: &str, start: usize) -> Option<usize> {
    let mut offset = start;
    let mut depth: usize = 0;
    for token in tokenize(text.get(start..)?, FrontmatterAllowed::No) {
        match token.kind {
            TokenKind::OpenBrace => depth = depth.checked_add(1)?,
            TokenKind::CloseBrace => {
                depth = depth.checked_sub(1)?;
                if depth == 0 {
                    return Some(offset);
                }
            }
            _ => {}
        }
        offset = offset.checked_add(usize::try_from(token.len).ok()?)?;
    }
    None
}
