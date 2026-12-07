//! A value of the program's handed to a method's island function at the proxies of another of
//! the family's slot types, and back.

use rustc_middle::ty::{self, Ty, TyCtxt};
use rydshift_ir::island::shim::values::wire_path;

use super::super::super::super::printed;

/// What makes `expression`, of `ty`, the value of the proxies `proxy_of` names each of the
/// method's own type parameters by, where `ty` holds any: the same values of the program's,
/// held as proxies generic over the family's slot types at another of them.
pub(super) fn recast<'tcx>(
    tcx: TyCtxt<'tcx>,
    ty: Ty<'tcx>,
    expression: &str,
    proxy_of: &dyn Fn(u32) -> Option<String>,
) -> Result<Option<String>, String> {
    let wire = wire_path();
    let names_own = |ty: Ty<'tcx>| {
        ty.walk().filter_map(|part| part.as_type()).any(|part| matches!(part.kind(), ty::Param(parameter) if proxy_of(parameter.index).is_some()))
    };
    if !names_own(ty) {
        return Ok(None);
    }
    let recast_part = |part: Ty<'tcx>, name: &str| -> Result<String, String> {
        Ok(recast(tcx, part, name, proxy_of)?.unwrap_or_else(|| name.to_owned()))
    };
    match ty.kind() {
        ty::Param(parameter) => Ok(proxy_of(parameter.index)
            .map(|proxy| format!("{wire}::proxy::recast::<_, {proxy}>({expression})"))),
        // A proxy generic over the slot types is laid out as what it holds, whatever they are.
        ty::Ref(_, referred, mutability) => match referred.kind() {
            ty::Param(parameter) => Ok(proxy_of(parameter.index).map(|proxy| {
                let (mutable, from) = if mutability.is_mut() {
                    ("mut ", "from_mut")
                } else {
                    ("", "from_ref")
                };
                format!(
                    "unsafe {{ &{mutable}*crate::__rydshift_extern_core::ptr::{from}({expression}).cast::<{proxy}>() }}"
                )
            })),
            _ => Err(unrecast(ty)),
        },
        ty::Tuple(fields) => {
            let names: Vec<String> = (0..fields.len())
                .map(|index| format!("part{index}, "))
                .collect();
            let parts = fields
                .iter()
                .enumerate()
                .map(|(index, field)| {
                    recast_part(field, &format!("part{index}")).map(|part| format!("{part}, "))
                })
                .collect::<Result<Vec<String>, String>>()?;
            Ok(Some(format!(
                "{{ let ({}) = {expression}; ({}) }}",
                names.concat(),
                parts.concat()
            )))
        }
        ty::Adt(adt, arguments) if tcx.is_diagnostic_item(rustc_span::sym::Option, adt.did()) => {
            let value = recast_part(arguments.type_at(0), "value")?;
            Ok(Some(format!(
                "match {expression} {{ crate::__rydshift_extern_core::option::Option::Some(value) => crate::__rydshift_extern_core::option::Option::Some({value}), crate::__rydshift_extern_core::option::Option::None => crate::__rydshift_extern_core::option::Option::None }}"
            )))
        }
        ty::Adt(adt, arguments) if tcx.is_diagnostic_item(rustc_span::sym::Result, adt.did()) => {
            let value = recast_part(arguments.type_at(0), "value")?;
            let error = recast_part(arguments.type_at(1), "value")?;
            Ok(Some(format!(
                "match {expression} {{ crate::__rydshift_extern_core::result::Result::Ok(value) => crate::__rydshift_extern_core::result::Result::Ok({value}), crate::__rydshift_extern_core::result::Result::Err(value) => crate::__rydshift_extern_core::result::Result::Err({error}) }}"
            )))
        }
        ty::Adt(adt, arguments)
            if tcx.is_diagnostic_item(rustc_span::sym::ControlFlow, adt.did()) =>
        {
            let broken = recast_part(arguments.type_at(0), "value")?;
            let continued = recast_part(arguments.type_at(1), "value")?;
            Ok(Some(format!(
                "match {expression} {{ crate::__rydshift_extern_core::ops::ControlFlow::Continue(value) => crate::__rydshift_extern_core::ops::ControlFlow::Continue({continued}), crate::__rydshift_extern_core::ops::ControlFlow::Break(value) => crate::__rydshift_extern_core::ops::ControlFlow::Break({broken}) }}"
            )))
        }
        ty::Adt(adt, arguments)
            if adt.is_box() || tcx.is_diagnostic_item(rustc_span::sym::Vec, adt.did()) =>
        {
            let element = recast_part(arguments.type_at(0), "value")?;
            let collected = if adt.is_box() {
                "crate::__rydshift_extern_std::boxed::Box::new"
            } else {
                "crate::__rydshift_extern_core::iter::Iterator::collect"
            };
            Ok(Some(if adt.is_box() {
                format!("{collected}({{ let value = *{expression}; {element} }})")
            } else {
                format!(
                    "{collected}(crate::__rydshift_extern_core::iter::Iterator::map(crate::__rydshift_extern_core::iter::IntoIterator::into_iter({expression}), |value| {element}))"
                )
            }))
        }
        _ => Err(unrecast(ty)),
    }
}

/// Why `ty`, which holds a type of the method's own, cannot be held at the island value's types.
fn unrecast(ty: Ty<'_>) -> String {
    format!(
        "rydshift: an island value's method takes or answers `{}`, which holds a type of its own its table cannot hold at the island value's slot types; this is a bug in rydshift",
        printed(ty)
    )
}
