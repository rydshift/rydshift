//! A raw pointer to a trait object, a slice or text cast `as` one to a struct that holds it in its
//! last field, beside fields that take no bytes: a pointer to the struct made around what it
//! points at, which lies where that does. Rust lays the last field at the struct's start, as the
//! fields before it take no bytes.

use rustc_abi::Variants;
use rustc_middle::ty::{AdtDef, GenericArgsRef, Ty, TyKind, TypingEnv, Unnormalized};
use rydshift_ir::constructor::StdConstructor;
use rydshift_ir::std_item::StdType;

use crate::resolve::Resolver;
use crate::resolve::expr::aggregate::made_by_call;
use crate::resolve::paths::std_path;

/// A struct on the way from the struct a pointer is cast to point at to what it pointed at.
pub(in crate::resolve) struct WrappingLevel<'tcx> {
    pub(in crate::resolve) adt: AdtDef<'tcx>,
    pub(in crate::resolve) arguments: GenericArgsRef<'tcx>,
    /// Its last field, which holds the next struct on the way, or what the pointer pointed at.
    pub(in crate::resolve) field: usize,
    /// Each other field and its type, which takes no bytes.
    pub(in crate::resolve) others: Vec<(usize, Ty<'tcx>)>,
}

/// The structs `outer` wraps `inner` in, outermost first, where it is one a pointer to `inner`
/// is a pointer to as well: each holds the next, or `inner`, in its last field, and in each other
/// field a value that takes no bytes and that the translation writes (`calls/zeroed.rs`).
pub(in crate::resolve) fn wrapping_levels<'tcx>(
    resolver: &Resolver<'tcx>,
    typing_env: TypingEnv<'tcx>,
    outer: Ty<'tcx>,
    inner: Ty<'tcx>,
) -> Option<Vec<WrappingLevel<'tcx>>> {
    let tcx = resolver.tcx;
    let mut levels = Vec::new();
    let mut level = outer;
    while level != inner {
        let TyKind::Adt(adt, arguments) = level.kind() else {
            return None;
        };
        if !adt.is_struct() {
            return None;
        }
        let fields = &adt.non_enum_variant().fields;
        let last = fields.len().checked_sub(1)?;
        let mut others = Vec::new();
        let mut next = None;
        for (index, field) in fields.iter().enumerate() {
            let ty = tcx
                .try_normalize_erasing_regions(
                    typing_env,
                    Unnormalized::new_wip(field.ty(tcx, *arguments).skip_norm_wip()),
                )
                .ok()?;
            if index == last {
                next = Some(ty);
            } else if written_zero_sized(resolver, typing_env, ty) {
                others.push((index, ty));
            } else {
                return None;
            }
        }
        levels.push(WrappingLevel {
            adt: *adt,
            arguments: *arguments,
            field: last,
            others,
        });
        level = next?;
    }
    Some(levels)
}

/// Whether `ty` takes no bytes and has a value the translation writes. A type whose layout is not
/// known here, as a type parameter's, is not known to take none.
fn written_zero_sized<'tcx>(
    resolver: &Resolver<'tcx>,
    typing_env: TypingEnv<'tcx>,
    ty: Ty<'tcx>,
) -> bool {
    let tcx = resolver.tcx;
    let Ok(normalized) = tcx.try_normalize_erasing_regions(typing_env, Unnormalized::new_wip(ty))
    else {
        return false;
    };
    let Ok(layout) = tcx.layout_of(typing_env.as_query_input(normalized)) else {
        return false;
    };
    if !layout.is_zst() || layout.is_uninhabited() {
        return false;
    }
    let variant = match &layout.variants {
        Variants::Single { index } => Some(*index),
        Variants::Empty | Variants::Multiple { .. } => None,
    };
    match normalized.kind() {
        TyKind::Tuple(fields) => fields
            .iter()
            .all(|field| written_zero_sized(resolver, typing_env, field)),
        // An empty array holds no element to write.
        TyKind::Array(element, length) => {
            length.try_to_target_usize(tcx) == Some(0)
                || written_zero_sized(resolver, typing_env, *element)
        }
        TyKind::Adt(adt, _) if tcx.lang_items().maybe_uninit() == Some(adt.did()) => true,
        TyKind::Adt(adt, arguments) if adt.is_manually_drop() => {
            written_zero_sized(resolver, typing_env, arguments.type_at(0))
        }
        TyKind::Adt(adt, arguments) if !adt.is_union() => {
            let Some(declared) = variant.and_then(|index| adt.variants().get(index)) else {
                return false;
            };
            let constructed = resolver.is_user(adt.did())
                || StdType::parse(&std_path(tcx, adt.did())).is_some_and(|std_type| {
                    StdConstructor::parse(std_type, declared.name.as_str()).is_some()
                        || made_by_call(std_type).is_some()
                });
            constructed
                && declared.fields.iter().all(|field| {
                    written_zero_sized(
                        resolver,
                        typing_env,
                        field.ty(tcx, *arguments).skip_norm_wip(),
                    )
                })
        }
        _ => false,
    }
}
