//! Type-level need scanning and `static mut` place detection shared by `classify::scan`.

use rustc_hir::Mutability;
use rustc_hir::def_id::DefId;
use rustc_middle::thir::{Expr, ExprKind, Thir};
use rustc_middle::ty::{Ty, TyCtxt, TyKind};
use rustc_span::{DUMMY_SP, Span};
use rydshift_ir::need::Need;

use crate::resolve::paths::std_key;

/// The needs of having a value of type `ty`: what the type is made of, through its type
/// arguments, but not through the fields of the structs, enums and unions it names.
pub(super) fn type_needs(tcx: TyCtxt<'_>, ty: Ty<'_>, span: Span, sites: &mut Vec<(Need, Span)>) {
    let mut parts = ty.walk();
    while let Some(argument) = parts.next() {
        let Some(part) = argument.as_type() else {
            continue;
        };
        let need = match part.kind() {
            TyKind::Adt(adt, _) if adt.is_phantom_data() => {
                parts.skip_current_subtree();
                continue;
            }
            TyKind::RawPtr(..) => Need::RawPointer,
            TyKind::Adt(..) if part.is_simd() => Need::Simd,
            TyKind::Adt(adt, _) if !adt.did().is_local() => {
                match Need::of_std_type(&std_key(tcx, adt.did())) {
                    Some(need) => need,
                    None => continue,
                }
            }
            TyKind::Foreign(_) => Need::ForeignItem,
            _ => continue,
        };
        if !sites.contains(&(need, span)) {
            sites.push((need, span));
        }
    }
}

/// Whether having a value of type `ty` needs anything a back end may not express.
pub(in crate::resolve) fn has_needs(tcx: TyCtxt<'_>, ty: Ty<'_>) -> bool {
    let mut sites = Vec::new();
    type_needs(tcx, ty, DUMMY_SP, &mut sites);
    !sites.is_empty()
}

/// The `static mut` that `expr` is the place of, when it is one: rustc reaches it by
/// dereferencing a raw pointer to it.
pub(in crate::resolve) fn static_mut_place(
    tcx: TyCtxt<'_>,
    thir: &Thir<'_>,
    expr: &Expr<'_>,
) -> Option<DefId> {
    let ExprKind::Deref { arg } = &expr.kind else {
        return None;
    };
    let ExprKind::StaticRef { def_id, .. } = &thir[*arg].kind else {
        return None;
    };
    (tcx.static_mutability(*def_id) == Some(Mutability::Mut) && !tcx.is_foreign_item(*def_id))
        .then_some(*def_id)
}
