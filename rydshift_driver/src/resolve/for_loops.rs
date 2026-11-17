//! Recognizing the compiler's nested `for` loop desugaring.

use rustc_middle::middle::region::Scope;
use rustc_middle::thir::{ArmId, ExprId, ExprKind, Pat, PatKind, StmtKind, Thir};

pub(super) fn strip_scopes(thir: &Thir<'_>, mut id: ExprId) -> ExprId {
    while let ExprKind::Scope { value, .. } = &thir[id].kind {
        id = *value;
    }
    id
}

/// The first operand of the call under the scopes around `scrutinee`: what a `for` loop
/// iterates, or what `?` is applied to.
pub(super) fn call_operand(thir: &Thir<'_>, scrutinee: ExprId) -> Option<ExprId> {
    match &thir[scrutinee].kind {
        ExprKind::Scope { value, .. } => call_operand(thir, *value),
        ExprKind::Call { args, .. } => args.first().copied(),
        _ => None,
    }
}

fn scoped_loop(
    thir: &Thir<'_>,
    id: ExprId,
) -> Option<(Option<rustc_middle::middle::region::Scope>, ExprId)> {
    match &thir[id].kind {
        ExprKind::Scope {
            value,
            region_scope,
            ..
        } => match &thir[*value].kind {
            ExprKind::Loop { body } => Some((Some(*region_scope), *body)),
            _ => scoped_loop(thir, *value),
        },
        ExprKind::NeverToAny { source } => scoped_loop(thir, *source),
        ExprKind::Loop { body } => Some((None, *body)),
        _ => None,
    }
}

/// The `loop` under the scopes and coercions around it.
pub(super) fn looped_under_scopes(thir: &Thir<'_>, id: ExprId) -> Option<ExprId> {
    match &thir[id].kind {
        ExprKind::Loop { .. } => Some(id),
        ExprKind::Scope { value, .. } | ExprKind::NeverToAny { source: value } => {
            looped_under_scopes(thir, *value)
        }
        _ => None,
    }
}

/// What a `for` loop goes over.
#[derive(Clone, Copy)]
pub(super) struct ForIterable {
    /// The expression after `in`.
    pub collection: ExprId,
    /// The call that makes its iterator.
    pub iterator: ExprId,
}

pub(super) fn for_loop_parts<'t, 'tcx>(
    thir: &'t Thir<'tcx>,
    scrutinee: ExprId,
    arms: &[ArmId],
) -> Option<(Option<Scope>, ForIterable, &'t Pat<'tcx>, ExprId)> {
    let iterable = ForIterable {
        collection: call_operand(thir, scrutinee)?,
        iterator: strip_scopes(thir, scrutinee),
    };
    let outer_arm = arms.first().map(|arm| &thir[*arm])?;
    let (loop_scope, loop_body) = scoped_loop(thir, outer_arm.body)?;
    let block_expr = strip_scopes(thir, loop_body);
    let ExprKind::Block { block } = &thir[block_expr].kind else {
        return None;
    };
    let block = &thir[*block];
    let inner = match (block.expr, block.stmts.as_ref()) {
        (Some(tail), []) => tail,
        (None, [statement]) => match &thir[*statement].kind {
            StmtKind::Expr { expr, .. } => *expr,
            StmtKind::Let { .. } => return None,
        },
        _ => return None,
    };
    let ExprKind::Match { arms, .. } = &thir[strip_scopes(thir, inner)].kind else {
        return None;
    };
    arms.iter().find_map(|arm| {
        let arm = &thir[*arm];
        match &arm.pattern.kind {
            PatKind::Variant {
                variant_index,
                subpatterns,
                ..
            } if variant_index.as_usize() == 1 => subpatterns
                .first()
                .map(|field| (loop_scope, iterable, &field.pattern, arm.body)),
            _ => None,
        }
    })
}
