//! Type-level need scanning and `static mut` place detection shared by `classify::scan`.

use rustc_hir::Mutability;
use rustc_hir::def_id::DefId;
use rustc_middle::thir::{Expr, ExprKind, Thir};
use rustc_middle::ty::{Ty, TyCtxt, TyKind};
use rustc_span::{DUMMY_SP, Span};
use rydshift_ir::need::Need;
use rydshift_ir::std_item::item::StdItem;

use crate::resolve::calls::reference_pointers::REFERENCE_POINTERS;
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

/// The need of calling the standard function `function`, at `path`, for what it does through a
/// raw pointer: one whose signature has a raw pointer reaches memory through it, unless it is an
/// item the back ends know, as the operations on a pointer at a whole value are, or one the driver
/// writes as a coercion.
pub(super) fn pointer_function_need(tcx: TyCtxt<'_>, function: DefId, path: &str) -> Option<Need> {
    // An `AtomicPtr`'s `fetch_*` other than `fetch_update` changes the address it holds, under
    // the name an integer atomic's has.
    let arithmetic = path
        .strip_prefix("core::sync::atomic::Atomic::")
        .is_some_and(|method| method.starts_with("fetch_") && method != "fetch_update");
    if !matches!(
        tcx.crate_name(function.krate).as_str(),
        "core" | "alloc" | "std"
    ) || (StdItem::parse(path).is_some() && !arithmetic)
        || REFERENCE_POINTERS.contains(&path)
    {
        return None;
    }
    let signature = tcx.fn_sig(function).instantiate_identity().skip_binder();
    signature
        .inputs_and_output
        .iter()
        .any(|part| {
            part.walk()
                .filter_map(|inner| inner.as_type())
                .any(|inner| inner.is_raw_ptr())
        })
        .then_some(Need::PointerMemory)
}

/// The need of a cast from `source` to `target` for what it does through a raw pointer: a pointer
/// made of an integer or a function points at no value the program has, and one cast to point at
/// another type reads its memory as that type. A pointer may be erased to `*const ()` and back,
/// and one to a trait object made thin, where the object is of the type it is cast to.
pub(super) fn pointer_cast_need<'tcx>(
    tcx: TyCtxt<'tcx>,
    source: Ty<'tcx>,
    target: Ty<'tcx>,
) -> Option<Need> {
    let (TyKind::RawPtr(target_pointee, _), source_kind) = (target.kind(), source.kind()) else {
        return None;
    };
    let TyKind::RawPtr(source_pointee, _) = source_kind else {
        return (!source.is_ref()).then_some(Need::PointerMemory);
    };
    let source_pointee = tcx.erase_and_anonymize_regions(*source_pointee);
    let target_pointee = tcx.erase_and_anonymize_regions(*target_pointee);
    let kept = source_pointee == target_pointee
        || source_pointee.is_unit()
        || target_pointee.is_unit()
        || matches!(source_pointee.kind(), TyKind::Dynamic(..));
    (!kept).then_some(Need::PointerMemory)
}
