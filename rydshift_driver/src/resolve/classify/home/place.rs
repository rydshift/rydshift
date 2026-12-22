//! Where in its source what names the items of a module is written: the end of the module, or
//! where that has code after it on its line, the end of another of its lines; and how the exports
//! of a module whose source is another's too reach one that names them.

use std::collections::BTreeSet;
use std::path::PathBuf;

use rustc_hir::def::DefKind;
use rustc_hir::def_id::{CRATE_DEF_ID, LocalDefId};
use rustc_lexer::{FrontmatterAllowed, TokenKind, tokenize};
use rustc_middle::ty::TyCtxt;
use rustc_span::def_id::LocalModId;
use rustc_span::{BytePos, SourceFile};
use rydshift_ir::island::classification::homes::{Place, Relay};
use rydshift_ir::island::classification::refusals::CannotCross;
use rydshift_ir::island::manifest::Position;

use super::super::crossing::proxies::values::{is_homed_values_module, is_values_module};
use super::file_of;

/// The end of the module `module` as a place in its source, or why nothing can be written
/// there.
pub(in crate::resolve) fn module_end(
    tcx: TyCtxt<'_>,
    module: LocalDefId,
) -> Result<Place, CannotCross> {
    // One the driver writes into another module is no source of the crate's: what names its
    // items is written around it, as around a module a macro writes.
    if is_homed_values_module(tcx, module) {
        return Err(CannotCross::ModuleFromMacro);
    }
    let (contents, declaration) = tcx.hir_get_module(LocalModId::new_unchecked(module));
    let inner = contents.spans.inner_span;
    if inner.from_expansion() || declaration.from_expansion() {
        return Err(CannotCross::ModuleFromMacro);
    }
    let file = file_of(tcx, inner).ok_or(CannotCross::ModuleWithoutFile)?;
    // The island values are written into the island's crate as a module of their own, which
    // what names their items is written into.
    if is_values_module(tcx, module) {
        return Ok(Place {
            file,
            position: Position::IslandValues,
        });
    }
    // A module written between braces is inside its own declaration; one with a file of its
    // own, as the crate's root is, ends where the file does.
    if module == CRATE_DEF_ID || !declaration.contains(inner) {
        return Ok(Place {
            file,
            position: Position::End,
        });
    }
    // The contents of a module between braces end with the brace that closes it.
    let brace = BytePos(inner.hi().0.saturating_sub(1));
    let source = tcx.sess.source_map().lookup_source_file(brace);
    let text = source.src.as_ref().ok_or(CannotCross::ModuleWithoutFile)?;
    let start = usize::try_from(source.relative_position(brace).0)
        .ok()
        .ok_or(CannotCross::ModuleWithoutFile)?;
    let closing = text.get(start..).ok_or(CannotCross::ModuleFromMacro)?;
    let after = closing
        .strip_prefix('}')
        .ok_or(CannotCross::ModuleFromMacro)?;
    if ends_its_line(after) {
        return Ok(Place {
            file,
            position: Position::Brace(u64::from(source.original_relative_byte_pos(brace).0)),
        });
    }
    // Written before that brace, it would move what follows along the line: it is written where
    // another line of the module ends instead.
    let after = line_end_inside(tcx, (module, declaration, brace), &source, text)
        .ok_or(CannotCross::CodeAfterModule)?;
    Ok(Place {
        file,
        position: Position::After(u64::from(source.original_relative_byte_pos(after).0)),
    })
}

/// Whether `rest`, what follows a place on its line and past it, holds nothing on that line but
/// blank space and a comment.
pub(super) fn ends_its_line(rest: &str) -> bool {
    let line = rest.lines().next().unwrap_or_default().trim_start();
    line.is_empty() || line.starts_with("//")
}

/// The last place of the module `module`, written between braces of `text` before `brace`, after
/// which its line holds nothing but blank space and a comment: where its opening brace or one of
/// its items ends.
fn line_end_inside(
    tcx: TyCtxt<'_>,
    (module, declaration, brace): (LocalDefId, rustc_span::Span, BytePos),
    source: &SourceFile,
    text: &str,
) -> Option<BytePos> {
    let relative = |position: BytePos| usize::try_from(source.relative_position(position).0).ok();
    let (contents, _) = tcx.hir_get_module(LocalModId::new_unchecked(module));
    let start = relative(declaration.lo())?;
    let mut offset = start;
    let mut opening = None;
    for token in tokenize(text.get(start..)?, FrontmatterAllowed::No) {
        offset = offset.checked_add(usize::try_from(token.len).ok()?)?;
        if token.kind == TokenKind::OpenBrace {
            opening = Some(offset);
            break;
        }
    }
    let opened = BytePos(
        declaration
            .lo()
            .0
            .checked_add(u32::try_from(opening?.checked_sub(start)?).ok()?)?,
    );
    contents
        .item_ids
        .iter()
        .map(|item| tcx.hir_item(*item).span)
        .filter(|span| !span.from_expansion())
        .map(|span| span.hi())
        .chain(std::iter::once(opened))
        .filter(|end| *end < brace)
        .filter(|end| {
            relative(*end)
                .and_then(|at| text.get(at..))
                .is_some_and(ends_its_line)
        })
        .max()
}

/// The source file of the crate's root module.
pub(in super::super) fn root_file(tcx: TyCtxt<'_>) -> Option<PathBuf> {
    module_end(tcx, CRATE_DEF_ID).ok().map(|end| end.file)
}

/// The files that are the source of more than one module. What is written at the end of
/// such a file is written into each of those modules.
pub(in crate::resolve) fn shared_files(
    tcx: TyCtxt<'_>,
    modules: &[LocalDefId],
) -> BTreeSet<PathBuf> {
    let mut seen = BTreeSet::new();
    let mut shared = BTreeSet::new();
    for module in modules {
        if let Ok(Place {
            file,
            position: Position::End,
        }) = module_end(tcx, *module)
            && !seen.insert(file.clone())
        {
            shared.insert(file);
        }
    }
    shared
}

/// Where what must name the items of `module` is written: the end of the module, unless
/// its file is another module's source too.
pub(in crate::resolve) fn place(
    tcx: TyCtxt<'_>,
    module: LocalDefId,
    shared: &BTreeSet<PathBuf>,
) -> Result<Place, CannotCross> {
    let end = module_end(tcx, module)?;
    if shared.contains(&end.file) {
        return Err(CannotCross::ModuleFileShared);
    }
    Ok(end)
}

/// Where what must name the items of `module` is written, and the modules what it exports is
/// handed out through, where its file is another module's source too: every module around it
/// out to the nearest whose source is its own.
pub(in super::super) fn relayed(
    tcx: TyCtxt<'_>,
    module: LocalDefId,
    shared: &BTreeSet<PathBuf>,
) -> Result<(Place, Relay), CannotCross> {
    let end = module_end(tcx, module)?;
    let mut copied = shared.contains(&end.file);
    let mut through = Vec::new();
    let mut current = module;
    while copied {
        let outer = tcx.local_parent(current);
        if tcx.def_kind(outer) != DefKind::Mod {
            return Err(CannotCross::OutsideModule);
        }
        let outer_end = module_end(tcx, outer)?;
        copied = shared.contains(&outer_end.file);
        through.push((outer_end, tcx.item_ident(current.to_def_id()).to_string()));
        current = outer;
    }
    Ok((end, Relay(through)))
}

/// The nearest module around `module`, which a macro writes, that has source of its own, with
/// the path from it to `module`, each module's name.
pub(super) fn written_around(
    tcx: TyCtxt<'_>,
    module: LocalDefId,
    shared: &BTreeSet<PathBuf>,
) -> Result<(LocalDefId, Vec<String>, Place, Relay), CannotCross> {
    let mut path = Vec::new();
    let mut current = module;
    loop {
        if current == CRATE_DEF_ID {
            return Err(CannotCross::ModuleFromMacro);
        }
        let outer = tcx.local_parent(current);
        if tcx.def_kind(outer) != DefKind::Mod {
            return Err(CannotCross::ModuleFromMacro);
        }
        path.push(tcx.item_ident(current.to_def_id()).to_string());
        match relayed(tcx, outer, shared) {
            Ok((place, relay)) => {
                path.reverse();
                return Ok((outer, path, place, relay));
            }
            Err(CannotCross::ModuleFromMacro) => current = outer,
            Err(other) => return Err(other),
        }
    }
}
