//! Where what names an item declared in a function's body is written: among the items of the block
//! that declares it, which see each other wherever each is in the block, at the end of a line of
//! that block where nothing but a comment follows.

use rustc_hir::Node;
use rustc_hir::def::DefKind;
use rustc_hir::def_id::LocalDefId;
use rustc_middle::ty::TyCtxt;
use rustc_span::BytePos;
use rydshift_ir::island::classification::homes::Place;
use rydshift_ir::island::classification::refusals::CannotCross;
use rydshift_ir::island::manifest::Position;

use super::file_of;
use super::place::ends_its_line;

/// Whether an item whose parent is `parent` is declared in a body: a function's, a closure's or a
/// constant's.
pub(in super::super) fn in_body(tcx: TyCtxt<'_>, parent: LocalDefId) -> bool {
    matches!(
        tcx.def_kind(parent),
        DefKind::Fn
            | DefKind::AssocFn
            | DefKind::Closure
            | DefKind::Const
            | DefKind::AssocConst
            | DefKind::Static { .. }
            | DefKind::AnonConst
            | DefKind::SyntheticCoroutineBody
    )
}

/// The place among the items of the block that declares `item`.
pub(in super::super) fn block_place(
    tcx: TyCtxt<'_>,
    item: LocalDefId,
) -> Result<Place, CannotCross> {
    let hir = tcx.local_def_id_to_hir_id(item);
    let span = tcx.hir_span(hir);
    if span.from_expansion() {
        return Err(CannotCross::ModuleFromMacro);
    }
    let file = file_of(tcx, span).ok_or(CannotCross::ModuleWithoutFile)?;
    let block = tcx
        .hir_parent_iter(hir)
        .find_map(|(_, node)| match node {
            Node::Block(block) => Some(block),
            _ => None,
        })
        .ok_or(CannotCross::OutsideModule)?;
    let source = tcx.sess.source_map().lookup_source_file(span.hi());
    let text = source.src.as_ref().ok_or(CannotCross::ModuleWithoutFile)?;
    let relative = |position: BytePos| usize::try_from(source.relative_position(position).0).ok();
    let rest = |position: BytePos| relative(position).and_then(|at| text.get(at..));
    // Past the brace that opens the block, where the block's span begins with it.
    let opened = rest(block.span.lo())
        .is_some_and(|rest| rest.starts_with('{'))
        .then(|| BytePos(block.span.lo().0.saturating_add(1)));
    let at = block
        .stmts
        .iter()
        .map(|statement| statement.span)
        .filter(|statement| !statement.from_expansion())
        .map(|statement| statement.hi())
        .chain(opened)
        .filter(|end| rest(*end).is_some_and(ends_its_line))
        .max()
        .ok_or(CannotCross::CodeAfterModule)?;
    Ok(Place {
        file,
        position: Position::Block(u64::from(source.original_relative_byte_pos(at).0)),
    })
}
