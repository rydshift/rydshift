//! The numbers the target the crate is compiled for gives the names of its C library that an island
//! numbers as it does, read from the `libc` crate the standard library links, as rustc evaluates
//! its constants for the target.

use rustc_hir::def::{DefKind, Res};
use rustc_middle::mir::ConstValue;
use rustc_middle::ty::{TyCtxt, TyKind};
use rustc_span::def_id::CRATE_DEF_INDEX;
use rustc_span::def_id::DefId;
use rydshift_ir::island::numbering::{LibcName, Numbering};

/// The numbering of the target `tcx` compiles for. A target that is not unix's has none, and its
/// island keeps WASI's.
pub(crate) fn numbering(tcx: TyCtxt<'_>) -> Result<Numbering, String> {
    if !tcx
        .sess
        .target
        .families
        .iter()
        .any(|family| family == "unix")
    {
        return Ok(Numbering::default());
    }
    // A session that loads no `libc`, with no crate of it linking std, has nothing that reads a
    // number of the C library, so WASI's is as exact as any.
    let Some(libc) = tcx
        .crates(())
        .iter()
        .copied()
        .find(|krate| tcx.crate_name(*krate).as_str() == "libc")
    else {
        return Ok(Numbering::default());
    };
    let root = DefId {
        krate: libc,
        index: CRATE_DEF_INDEX,
    };
    let mut values = Vec::new();
    for child in tcx.module_children(root) {
        let Some(name) = LibcName::parse(child.ident.name.as_str()) else {
            continue;
        };
        let Res::Def(DefKind::Const, constant) = child.res else {
            continue;
        };
        values.push((name, value_of(tcx, constant, name)?));
    }
    Ok(Numbering::of(values))
}

/// The value of `constant`, the `libc` crate's `name`, as an integer of its type.
fn value_of(tcx: TyCtxt<'_>, constant: DefId, name: LibcName) -> Result<i64, String> {
    let failed = || {
        format!(
            "rydshift: the `libc` crate's `{}` is no integer rustc evaluates",
            name.name()
        )
    };
    let Ok(ConstValue::Scalar(scalar)) = tcx.const_eval_poly(constant) else {
        return Err(failed());
    };
    let Ok(int) = scalar.try_to_scalar_int() else {
        return Err(failed());
    };
    let bits = int.to_bits_unchecked();
    let size = int.size().bits();
    let ty = tcx
        .type_of(constant)
        .instantiate_identity()
        .skip_normalization();
    let value = match ty.kind() {
        TyKind::Int(_) => {
            let shift = 128_u64.saturating_sub(size);
            // The value's bits moved to the top, read as signed and moved back: its sign extended.
            i64::try_from((bits << shift).cast_signed() >> shift)
        }
        TyKind::Uint(_) => i64::try_from(bits),
        _ => return Err(failed()),
    };
    value.map_err(|error| format!("{}: {error}", failed()))
}
