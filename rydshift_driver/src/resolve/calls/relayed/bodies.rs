//! The calls a body makes, and the closures it makes.

use rustc_hir::def_id::DefId;
use rustc_middle::mir::{AggregateKind, Body, Rvalue, StatementKind, TerminatorKind};
use rustc_middle::ty::{GenericArgsRef, Ty, TyCtxt};
use rustc_span::Span;

/// A call in a body, whose types are as the body writes them.
pub(super) struct MirCall<'tcx> {
    pub(super) called: Ty<'tcx>,
    pub(super) operands: Vec<Ty<'tcx>>,
    pub(super) fn_span: Span,
}

pub(super) fn calls<'mir, 'tcx>(
    body: &'mir Body<'tcx>,
    tcx: TyCtxt<'tcx>,
) -> impl Iterator<Item = MirCall<'tcx>> {
    body.basic_blocks.iter().filter_map(move |block| {
        let TerminatorKind::Call {
            func,
            args,
            fn_span,
            ..
        } = &block.terminator.as_ref()?.kind
        else {
            return None;
        };
        Some(MirCall {
            called: func.ty(body, tcx),
            operands: args
                .iter()
                .map(|argument| argument.node.ty(body, tcx))
                .collect(),
            fn_span: *fn_span,
        })
    })
}

/// The closures a body makes, and what each is of.
pub(super) fn closures_made<'mir, 'tcx>(
    body: &'mir Body<'tcx>,
) -> impl Iterator<Item = (DefId, GenericArgsRef<'tcx>)> {
    body.basic_blocks
        .iter()
        .flat_map(|block| &block.statements)
        .filter_map(|statement| {
            if let StatementKind::Assign(assigned) = &statement.kind
                && let Rvalue::Aggregate(kind, _) = &assigned.1
                && let AggregateKind::Closure(made, arguments) = **kind
            {
                Some((made, arguments))
            } else {
                None
            }
        })
}
